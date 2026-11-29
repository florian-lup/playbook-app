// Rebuilds the bundled game catalogue (`src-tauri/src/game/catalogue.json`)
// from Discord's detectable applications list.
//
// Only Windows games with at least one non-launcher executable are kept.
// Run with `pnpm catalogue:update`. This is meant to move to the backend.

import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const SOURCE_URL = "https://discord.com/api/v9/applications/detectable";
const OUTPUT_URL = new URL(
	"../src-tauri/src/game/catalogue.json",
	import.meta.url,
);

/** A much smaller result means the source changed shape; keep the old file. */
const MIN_EXPECTED_GAMES = 5000;

/**
 * Games whose exe FileVersion is the game patch. For most other games it is
 * an engine or build-tool version, so the app reports no version for them.
 */
const VERSION_FROM_EXE = new Set([
	"356875762940379136", // World of Warcraft
	"426525131276550144", // World of Warcraft Public Test
	"615752773690064908", // World of Warcraft Classic
	"1553234742529364018", // World of Warcraft: Forever
]);

/** Windows, non-launcher executables of one application, without duplicates. */
function windowsExecutables(application) {
	const executables = [];
	const seen = new Set();

	for (const executable of application.executables ?? []) {
		if (executable.os !== "win32" || executable.is_launcher) continue;
		if (typeof executable.name !== "string") continue;

		// A leading `>` only appears on plain file names, which the app
		// already matches exactly.
		const name = executable.name
			.replace(/^>/, "")
			.replaceAll("\\", "/")
			.toLowerCase();
		if (!name) continue;

		const args = executable.arguments || undefined;
		const key = `${name}\n${args ?? ""}`;
		if (seen.has(key)) continue;
		seen.add(key);

		executables.push(args ? { name, arguments: args } : { name });
	}

	return executables;
}

function compareIds(a, b) {
	const left = BigInt(a.id);
	const right = BigInt(b.id);
	if (left === right) return 0;
	return left < right ? -1 : 1;
}

const response = await fetch(SOURCE_URL);
if (!response.ok) {
	throw new Error(
		`Fetching ${SOURCE_URL} failed: ${response.status} ${response.statusText}`,
	);
}

const applications = await response.json();
if (!Array.isArray(applications)) {
	throw new Error("Unexpected response: expected a list of applications");
}

const games = [];
for (const application of applications) {
	if (typeof application.id !== "string" || !/^\d+$/.test(application.id)) {
		continue;
	}
	if (typeof application.name !== "string" || !application.name) continue;

	const executables = windowsExecutables(application);
	if (executables.length === 0) continue;

	const game = { id: application.id, name: application.name, executables };
	if (VERSION_FROM_EXE.has(application.id)) game.versionFromExe = true;
	games.push(game);
}

if (games.length < MIN_EXPECTED_GAMES) {
	throw new Error(
		`Only ${games.length} games found (expected at least ${MIN_EXPECTED_GAMES}); catalogue left unchanged`,
	);
}

// Oldest application first. The app resolves an executable shared by two
// games to the earlier one, so the order must be stable between runs.
games.sort(compareIds);

// One game per line keeps diffs between snapshots readable.
const lines = games.map((game) => JSON.stringify(game));
await writeFile(OUTPUT_URL, `[\n${lines.join(",\n")}\n]\n`);

console.log(
	`Wrote ${games.length} games (from ${applications.length} applications) to ${fileURLToPath(OUTPUT_URL)}`,
);
