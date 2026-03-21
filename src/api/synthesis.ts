import { invoke } from "@tauri-apps/api/core";
import type { SynthesisParams, SynthesisResult } from "../types/synthesis";

export async function loadModel(modelId: string): Promise<void> {
  return invoke("load_model", { modelId });
}

export async function unloadModel(): Promise<void> {
  return invoke("unload_model");
}

export async function synthesize(params: SynthesisParams): Promise<SynthesisResult> {
  return invoke("synthesize", { params });
}
