import { invoke } from "@tauri-apps/api/core";

export type DetectedGame = {
	id: string;
	name: string;
	version: string | null;
	platform: string;
	displayLabel: string;
};

/** Poll the native process scanner for the active known game. */
export async function getDetectedGame(): Promise<DetectedGame | null> {
	return invoke<DetectedGame | null>("get_detected_game");
}
