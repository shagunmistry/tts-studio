import { invoke } from "@tauri-apps/api/core";

export async function playAudio(): Promise<void> {
  return invoke("play_audio");
}

export async function stopAudio(): Promise<void> {
  return invoke("stop_audio");
}

export async function exportAudio(path: string): Promise<void> {
  return invoke("export_audio", { path });
}
