import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import type { ModelManifest, InstalledModel, DownloadProgress } from "../types/model";
import * as modelsApi from "../api/models";

export type ModelTab = "installed" | "catalog" | "huggingface";

function useModelsStore() {
  const [available, setAvailable] = useState<ModelManifest[]>([]);
  const [installed, setInstalled] = useState<InstalledModel[]>([]);
  const [loading, setLoading] = useState(true);
  const [downloads, setDownloads] = useState<Map<string, DownloadProgress>>(new Map());
  const [error, setError] = useState<string | null>(null);
  const [loadFailed, setLoadFailed] = useState(false);
  const [tab, setTab] = useState<ModelTab | null>(null);
  const [query, setQuery] = useState("");

  const refresh = useCallback(async () => {
    try {
      const [avail, inst] = await Promise.all([
        modelsApi.listAvailableModels(),
        modelsApi.listInstalledModels(),
      ]);
      setAvailable(avail);
      setInstalled(inst);
      setLoadFailed(false);
    } catch (e) {
      setError(`Could not load models: ${e}`);
      setLoadFailed(true);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  // Chosen once, so that finishing a download does not switch tabs.
  // With nothing installed, the catalog is the useful place to start.
  useEffect(() => {
    if (!loading) setTab((current) => current ?? (installed.length ? "installed" : "catalog"));
  }, [loading]);

  const download = useCallback(
    async (modelId: string) => {
      setError(null);
      // Shown at once, so a second click cannot start the same download.
      setDownloads((prev) =>
        new Map(prev).set(modelId, {
          model_id: modelId,
          file_name: "",
          downloaded_bytes: 0,
          total_bytes: 0,
          status: "downloading",
        })
      );
      let settled = false;
      try {
        await modelsApi.downloadModel(modelId, (progress) => {
          if (settled) return;
          if (progress.status === "downloading") {
            setDownloads((prev) => new Map(prev).set(modelId, progress));
          } else if (progress.status === "failed") {
            setError(`Download failed: ${progress.error ?? modelId}`);
          }
        });
        await refresh();
      } catch (e) {
        setError(`Download failed: ${e}`);
      } finally {
        settled = true;
        setDownloads((prev) => {
          const next = new Map(prev);
          next.delete(modelId);
          return next;
        });
      }
    },
    [refresh]
  );

  const remove = useCallback(
    async (modelId: string) => {
      setError(null);
      try {
        await modelsApi.deleteModel(modelId);
      } catch (e) {
        setError(`Could not remove the model: ${e}`);
      }
      await refresh();
    },
    [refresh]
  );

  const clearError = useCallback(() => setError(null), []);

  return { available, installed, loading, loadFailed, tab, setTab, query, setQuery, downloads, error, clearError, download, remove, refresh };
}

const Context = createContext<ReturnType<typeof useModelsStore> | null>(null);

export function ModelsProvider({ children }: { children: ReactNode }) {
  return <Context.Provider value={useModelsStore()}>{children}</Context.Provider>;
}

export function useModels() {
  return useContext(Context)!;
}
