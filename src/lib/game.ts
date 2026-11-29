import { invoke } from "@tauri-apps/api/core";

export type DetectedGame = {
	id: string;
	name: string;
	version: string | null;
};

/** Header label, e.g. `World of Warcraft 12.1.5`. */
export function displayLabel(game: DetectedGame): string {
	return game.version ? `${game.name} ${game.version}` : game.name;
}

/** Poll the native process scanner for the active known game. */
export async function getDetectedGame(): Promise<DetectedGame | null> {
	return invoke<DetectedGame | null>("get_detected_game");
}
