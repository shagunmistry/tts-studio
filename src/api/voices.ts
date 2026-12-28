import { invoke } from "@tauri-apps/api/core";

export interface Voice {
  id: string;
  name: string;
  transcript: string;
  seconds: number;
}

const request = <T>(body: Record<string, string>) =>
  invoke<T>("voice_request", { request: body });

export const listVoices = () => request<{ voices: Voice[]; scripts: string[] }>({ cmd: "list" });
export const startRecording = () => request({ cmd: "record_start" });
export const saveRecording = (name: string, transcript: string) =>
  request<Voice>({ cmd: "record_stop", name, transcript });
export const addVoiceFromFile = (name: string, path: string, transcript: string) =>
  request<Voice>({ cmd: "add", name, path, transcript });
export const deleteVoice = (id: string) => request({ cmd: "delete", id });
