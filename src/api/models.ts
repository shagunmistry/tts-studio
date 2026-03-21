import { invoke } from "@tauri-apps/api/core";
import { Channel } from "@tauri-apps/api/core";
import type {
  ModelManifest,
  InstalledModel,
  DownloadProgress,
  ConversionProgress,
  PythonEnvStatus,
  HuggingFaceSearchResult,
  HfModelInfo,
} from "../types/model";

export async function listAvailableModels(): Promise<ModelManifest[]> {
  return invoke("list_available_models");
}

export async function listInstalledModels(): Promise<InstalledModel[]> {
  return invoke("list_installed_models");
}

export async function downloadModel(
  modelId: string,
  onProgress: (progress: DownloadProgress) => void
): Promise<void> {
  const channel = new Channel<DownloadProgress>();
  channel.onmessage = onProgress;
  return invoke("download_model", { modelId, onProgress: channel });
}

export async function deleteModel(modelId: string): Promise<void> {
  return invoke("delete_model", { modelId });
}

export async function searchHuggingFaceModels(
  query?: string,
  offset?: number,
  limit?: number
): Promise<HuggingFaceSearchResult> {
  return invoke("search_huggingface_models", { query, offset, limit });
}

export async function checkHfModelCompatibility(
  repoId: string
): Promise<HfModelInfo> {
  return invoke("check_hf_model_compatibility", { repoId });
}

export async function downloadHfModel(
  repoId: string,
  onProgress: (progress: DownloadProgress) => void
): Promise<void> {
  const channel = new Channel<DownloadProgress>();
  channel.onmessage = onProgress;
  return invoke("download_hf_model", { repoId, onProgress: channel });
}

export async function downloadAndConvertHfModel(
  repoId: string,
  onProgress: (progress: ConversionProgress) => void
): Promise<void> {
  const channel = new Channel<ConversionProgress>();
  channel.onmessage = onProgress;
  return invoke("download_and_convert_hf_model", {
    repoId,
    onProgress: channel,
  });
}

export async function checkPythonEnvironment(): Promise<PythonEnvStatus> {
  return invoke("check_python_environment");
}
