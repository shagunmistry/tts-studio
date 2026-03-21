import { useState, useEffect, useCallback } from "react";
import type { ModelManifest, InstalledModel, DownloadProgress } from "../types/model";
import * as modelsApi from "../api/models";

export function useModels() {
  const [available, setAvailable] = useState<ModelManifest[]>([]);
  const [installed, setInstalled] = useState<InstalledModel[]>([]);
  const [loading, setLoading] = useState(true);
  const [downloads, setDownloads] = useState<Map<string, DownloadProgress>>(new Map());

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const [avail, inst] = await Promise.all([
        modelsApi.listAvailableModels(),
        modelsApi.listInstalledModels(),
      ]);
      setAvailable(avail);
      setInstalled(inst);
    } catch (e) {
      console.error("Failed to load models:", e);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { refresh(); }, [refresh]);

  const download = useCallback(async (modelId: string) => {
    try {
      await modelsApi.downloadModel(modelId, (progress) => {
        setDownloads((prev) => new Map(prev).set(modelId, progress));
        if (progress.status === "completed") {
          refresh();
        }
      });
    } catch (e) {
      console.error("Download failed:", e);
    }
  }, [refresh]);

  const remove = useCallback(async (modelId: string) => {
    await modelsApi.deleteModel(modelId);
    refresh();
  }, [refresh]);

  return { available, installed, loading, downloads, download, remove, refresh };
}
