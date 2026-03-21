export interface ModelManifest {
  id: string;
  name: string;
  engine: string;
  description: string;
  size_mb: number;
  sample_rate: number;
  voices: VoiceInfo[];
  files: ModelFile[];
  source: ModelSource;
}

export interface VoiceInfo {
  id: string;
  name: string;
  language: string;
  quality: "low" | "medium" | "high";
}

export interface ModelFile {
  name: string;
  url: string;
  size_bytes: number;
}

export interface ModelSource {
  repo_id: string;
  revision: string;
}

export interface InstalledModel extends ModelManifest {
  path: string;
  installed_at: string;
}

export interface HuggingFaceModel {
  repoId: string;
  author: string;
  downloads: number;
  likes: number;
  libraryName: string;
  tags: string[];
  url: string;
}

export interface HuggingFaceSearchResult {
  models: HuggingFaceModel[];
  totalFetched: number;
}

export interface HfModelInfo {
  repoId: string;
  compatibility:
    | "piper"
    | "kokoro"
    | "onnx_unknown"
    | "convertible"
    | "incompatible";
  files: { path: string; size: number; url: string }[];
  totalSizeBytes: number;
}

export interface ConversionProgress {
  modelId: string;
  stage:
    | "downloading"
    | "provisioning"
    | "converting"
    | "completed"
    | "failed";
  progressPct: number;
  message: string;
  error?: string;
}

export interface PythonEnvStatus {
  provisioned: boolean;
  pythonPath: string;
  envSizeBytes: number;
}

export interface DownloadProgress {
  model_id: string;
  file_name: string;
  downloaded_bytes: number;
  total_bytes: number;
  status: "downloading" | "completed" | "failed";
  error?: string;
}
