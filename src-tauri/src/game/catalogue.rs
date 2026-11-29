//! Game catalogue: known Windows game executables and the game each belongs to.
//!
//! The data is a bundled snapshot (`catalogue.json`), rebuilt with
//! `pnpm catalogue:update`. It is meant to be served by the backend later.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

const BUNDLED_CATALOGUE: &str = include_str!("catalogue.json");

/// One game and the executables that identify it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogueGame {
    pub(crate) id: String,
    pub(crate) name: String,
    executables: Vec<Executable>,
    /// The exe's FileVersion is the game patch (not an engine version).
    #[serde(default)]
    pub(crate) version_from_exe: bool,
}

#[derive(Debug, Deserialize)]
struct Executable {
    /// Lowercase path suffix with `/` separators, e.g. `_retail_/wow.exe`.
    name: String,
    /// Text the command line must contain, for executables shared by several
    /// games (e.g. `javaw.exe`, `hl2.exe`).
    #[serde(default)]
    arguments: Option<String>,
}

/// Games indexed by executable file name.
#[derive(Debug, Default)]
pub(crate) struct Catalogue {
    games: Vec<CatalogueGame>,
    /// File name → `(game index, executable index)` in catalogue order.
    by_file_name: HashMap<String, Vec<(usize, usize)>>,
}

impl Catalogue {
    fn from_json(json: &str) -> serde_json::Result<Self> {
        let games: Vec<CatalogueGame> = serde_json::from_str(json)?;
        Ok(Self::new(games))
    }

    fn new(games: Vec<CatalogueGame>) -> Self {
        let mut by_file_name: HashMap<String, Vec<(usize, usize)>> = HashMap::new();
        for (game_index, game) in games.iter().enumerate() {
            for (exe_index, exe) in game.executables.iter().enumerate() {
                by_file_name
                    .entry(file_name(&exe.name).to_string())
                    .or_default()
                    .push((game_index, exe_index));
            }
        }
        Self {
            games,
            by_file_name,
        }
    }

    /// The game a running executable belongs to.
    ///
    /// The longest matching path suffix wins, so `_forever_/wow.exe` beats a
    /// plain `wow.exe`. An equal suffix goes to the entry that also names
    /// arguments, then to the earlier game in the catalogue.
    ///
    /// `command_line` is only called when a candidate requires arguments.
    pub(crate) fn find(
        &self,
        exe_path: &Path,
        command_line: impl FnOnce() -> Option<String>,
    ) -> Option<&CatalogueGame> {
        let path = normalize(exe_path);
        let candidates = self.by_file_name.get(file_name(&path))?;

        let on_path: Vec<(&CatalogueGame, &Executable)> = candidates
            .iter()
            .map(|&(game, exe)| (&self.games[game], &self.games[game].executables[exe]))
            .filter(|(_, exe)| is_path_suffix(&path, &exe.name))
            .collect();
        if on_path.is_empty() {
            return None;
        }

        let command_line = if on_path.iter().any(|(_, exe)| exe.arguments.is_some()) {
            command_line().map(|line| line.to_lowercase())
        } else {
            None
        };

        on_path
            .into_iter()
            .filter(|(_, exe)| match &exe.arguments {
                None => true,
                Some(arguments) => command_line
                    .as_deref()
                    .is_some_and(|line| line.contains(&arguments.to_lowercase())),
            })
            // `min_by_key` keeps the first of equal keys: the earlier game.
            .min_by_key(|(_, exe)| Reverse((exe.name.len(), exe.arguments.is_some())))
            .map(|(game, _)| game)
    }
}

/// The catalogue the app detects games with. Managed state.
///
/// Parsed from the bundled snapshot on first use.
#[derive(Default)]
pub(crate) struct GameCatalogue(OnceLock<Catalogue>);

impl GameCatalogue {
    pub(crate) fn get(&self) -> &Catalogue {
        self.0.get_or_init(|| {
            Catalogue::from_json(BUNDLED_CATALOGUE).unwrap_or_else(|err| {
                // Detection is a convenience: without a catalogue no game is
                // shown, which is better than taking the overlay down.
                eprintln!("[game] bundled catalogue is invalid: {err}");
                Catalogue::default()
            })
        })
    }
}

/// Lowercase with `/` separators, the form catalogue executables use.
fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/").to_lowercase()
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// True when `suffix` is the end of `path` and starts at a path segment.
fn is_path_suffix(path: &str, suffix: &str) -> bool {
    path.strip_suffix(suffix)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue() -> Catalogue {
        Catalogue::from_json(
            r#"[
                {"id":"1","name":"Any Wow","executables":[{"name":"wow.exe"}]},
                {"id":"2","name":"Retail","executables":[{"name":"_retail_/wow.exe"}],"versionFromExe":true},
                {"id":"3","name":"Forever","executables":[{"name":"_forever_/wow.exe"}]},
                {"id":"4","name":"Garry's Mod","executables":[{"name":"hl2.exe","arguments":"-game garrysmod"}]},
                {"id":"5","name":"Half-Life 2","executables":[{"name":"hl2.exe","arguments":"-game hl2"}]},
                {"id":"6","name":"Dark Souls II","executables":[{"name":"darksoulsii.exe"}]},
                {"id":"7","name":"Dark Souls II (duplicate)","executables":[{"name":"darksoulsii.exe"}]},
                {"id":"8","name":"Plain Java","executables":[{"name":"javaw.exe"}]},
                {"id":"9","name":"Minecraft","executables":[{"name":"javaw.exe","arguments":"net.minecraft.client.main.Main"}]}
            ]"#,
        )
        .unwrap()
    }

    fn find<'a>(
        catalogue: &'a Catalogue,
        path: &str,
        command_line: Option<&str>,
    ) -> Option<&'a str> {
        catalogue
            .find(Path::new(path), || command_line.map(str::to_string))
            .map(|game| game.name.as_str())
    }

    #[test]
    fn matches_file_name_in_any_folder() {
        let catalogue = catalogue();
        assert_eq!(
            find(&catalogue, r"D:\Games\Somewhere\Wow.exe", None),
            Some("Any Wow")
        );
    }

    #[test]
    fn longest_path_suffix_wins() {
        let catalogue = catalogue();
        assert_eq!(
            find(
                &catalogue,
                r"C:\Program Files (x86)\World of Warcraft\_forever_\Wow.exe",
                None
            ),
            Some("Forever")
        );
        assert_eq!(
            find(
                &catalogue,
                r"C:\Program Files (x86)\World of Warcraft\_retail_\Wow.exe",
                None
            ),
            Some("Retail")
        );
    }

    #[test]
    fn suffix_must_start_at_a_path_segment() {
        let catalogue = catalogue();
        assert_eq!(find(&catalogue, r"C:\Games\NotWow.exe", None), None);
        assert_eq!(
            find(&catalogue, r"C:\Games\my_retail_\Wow.exe", None),
            Some("Any Wow"),
            "`my_retail_` is not the `_retail_` folder"
        );
    }

    #[test]
    fn unknown_executable_is_not_a_game() {
        let catalogue = catalogue();
        assert_eq!(
            find(
                &catalogue,
                r"C:\Program Files (x86)\World of Warcraft\World of Warcraft Launcher.exe",
                None
            ),
            None
        );
    }

    #[test]
    fn arguments_pick_between_games_sharing_an_executable() {
        let catalogue = catalogue();
        let path = r"C:\Steam\steamapps\common\Half-Life 2\hl2.exe";
        assert_eq!(
            find(&catalogue, path, Some("hl2.exe -steam -game hl2")),
            Some("Half-Life 2")
        );
        assert_eq!(
            find(&catalogue, path, Some("hl2.exe -GAME GarrysMod")),
            Some("Garry's Mod")
        );
        assert_eq!(find(&catalogue, path, Some("hl2.exe -game other")), None);
        assert_eq!(find(&catalogue, path, None), None);
    }

    #[test]
    fn matching_arguments_beat_a_plain_entry() {
        let catalogue = catalogue();
        let path = r"C:\Java\bin\javaw.exe";
        assert_eq!(
            find(
                &catalogue,
                path,
                Some("javaw.exe net.minecraft.client.main.Main")
            ),
            Some("Minecraft")
        );
        assert_eq!(
            find(&catalogue, path, Some("javaw.exe -jar tool.jar")),
            Some("Plain Java")
        );
    }

    #[test]
    fn command_line_is_only_read_when_needed() {
        let catalogue = catalogue();
        let game = catalogue.find(Path::new(r"C:\Games\DarkSoulsII.exe"), || {
            panic!("no candidate requires arguments")
        });
        assert_eq!(game.map(|game| game.name.as_str()), Some("Dark Souls II"));
    }

    #[test]
    fn shared_executable_goes_to_the_earlier_game() {
        let catalogue = catalogue();
        assert_eq!(
            find(&catalogue, r"C:\Games\DarkSoulsII.exe", None),
            Some("Dark Souls II")
        );
    }

    #[test]
    fn version_flag_is_per_game() {
        let catalogue = catalogue();
        let retail = catalogue
            .find(Path::new(r"C:\WoW\_retail_\Wow.exe"), || None)
            .unwrap();
        assert!(retail.version_from_exe);
        let forever = catalogue
            .find(Path::new(r"C:\WoW\_forever_\Wow.exe"), || None)
            .unwrap();
        assert!(!forever.version_from_exe);
    }

    /// Guards the snapshot itself: it must parse, and the Blizzard titles the
    /// app is focused on must stay detectable after `pnpm catalogue:update`.
    #[test]
    fn bundled_catalogue_detects_blizzard_games() {
        let catalogue = Catalogue::from_json(BUNDLED_CATALOGUE).unwrap();
        assert!(catalogue.games.len() > 5000);

        let wow = r"C:\Program Files (x86)\World of Warcraft";
        let retail = catalogue
            .find(Path::new(&format!(r"{wow}\_retail_\Wow.exe")), || None)
            .unwrap();
        assert_eq!(retail.name, "World of Warcraft");
        assert!(retail.version_from_exe);

        let forever = catalogue
            .find(Path::new(&format!(r"{wow}\_forever_\Wow.exe")), || None)
            .unwrap();
        assert_eq!(forever.name, "World of Warcraft: Forever");
        assert!(forever.version_from_exe);

        assert_eq!(
            find(
                &catalogue,
                &format!(r"{wow}\_classic_era_\WowClassic.exe"),
                None
            ),
            Some("World of Warcraft Classic")
        );
        assert_eq!(
            find(
                &catalogue,
                &format!(r"{wow}\World of Warcraft Launcher.exe"),
                None
            ),
            None
        );
        assert_eq!(
            find(
                &catalogue,
                r"C:\Program Files (x86)\Battle.net\Battle.net.exe",
                None
            ),
            None
        );
        assert_eq!(
            find(
                &catalogue,
                r"C:\Program Files (x86)\Overwatch\_retail_\Overwatch.exe",
                None
            ),
            Some("Overwatch")
        );
    }
}
