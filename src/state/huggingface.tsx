import { createContext, useCallback, useContext, useRef, useState, type ReactNode } from "react";
import {
  searchHuggingFaceModels,
  checkHfModelCompatibility,
  downloadHfModel,
  downloadAndConvertHfModel,
  deleteModel,
} from "../api/models";
import type {
  HuggingFaceModel,
  HfModelInfo,
  DownloadProgress,
  ConversionProgress,
} from "../types/model";

const PAGE_SIZE = 50;

function useHuggingFaceStore() {
  const [models, setModels] = useState<HuggingFaceModel[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // null until the first search, which happens when the list is first shown.
  const [query, setQuery] = useState<string | null>(null);
  const [hasMore, setHasMore] = useState(true);
  const offsetRef = useRef(0);
  const requestRef = useRef(0);

  const [compatibilityCache, setCompatibilityCache] = useState<
    Map<string, HfModelInfo>
  >(new Map());
  const [checkingCompatibility, setCheckingCompatibility] = useState<
    Set<string>
  >(new Set());
  const [downloads, setDownloads] = useState<Map<string, DownloadProgress>>(
    new Map()
  );
  const [conversionProgress, setConversionProgress] = useState<
    Map<string, ConversionProgress>
  >(new Map());
  const [actionError, setActionError] = useState<string | null>(null);

  const fetchModels = useCallback(
    async (searchQuery: string, offset: number, append: boolean) => {
      const request = ++requestRef.current;
      setLoading(true);
      setError(null);
      try {
        const result = await searchHuggingFaceModels(
          searchQuery || undefined,
          offset,
          PAGE_SIZE
        );
        if (request !== requestRef.current) return;
        setModels((prev) =>
          append ? [...prev, ...result.models] : result.models
        );
        setHasMore(result.totalFetched >= PAGE_SIZE);
        offsetRef.current = offset + result.totalFetched;
      } catch (e) {
        if (request === requestRef.current) setError(e instanceof Error ? e.message : String(e));
      } finally {
        if (request === requestRef.current) setLoading(false);
      }
    },
    []
  );

  const search = useCallback(
    (newQuery: string) => {
      setQuery(newQuery);
      offsetRef.current = 0;
      fetchModels(newQuery, 0, false);
    },
    [fetchModels]
  );

  const loadMore = useCallback(() => {
    if (!loading && hasMore) {
      fetchModels(query ?? "", offsetRef.current, true);
    }
  }, [loading, hasMore, query, fetchModels]);

  const checkCompatibility = useCallback(async (repoId: string) => {
    setCheckingCompatibility((prev) => new Set(prev).add(repoId));
    try {
      const info = await checkHfModelCompatibility(repoId);
      setCompatibilityCache((prev) => new Map(prev).set(repoId, info));
    } catch (e) {
      setActionError(`Could not check ${repoId}: ${e}`);
    } finally {
      setCheckingCompatibility((prev) => {
        const next = new Set(prev);
        next.delete(repoId);
        return next;
      });
    }
  }, []);

  const downloadHf = useCallback(
    async (repoId: string, onComplete?: () => void) => {
      const sanitizedId = repoId.replace("/", "--");
      setActionError(null);
      setDownloads((prev) =>
        new Map(prev).set(sanitizedId, {
          model_id: sanitizedId,
          file_name: "",
          downloaded_bytes: 0,
          total_bytes: 0,
          status: "downloading",
        })
      );
      let settled = false;
      try {
        await downloadHfModel(repoId, (progress) => {
          if (settled) return;
          setDownloads((prev) => new Map(prev).set(sanitizedId, progress));
        });
        settled = true;
        setDownloads((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        onComplete?.();
      } catch (e) {
        settled = true;
        setDownloads((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        setActionError(e instanceof Error ? e.message : String(e));
      }
    },
    []
  );

  const convertHf = useCallback(
    async (repoId: string, onComplete?: () => void) => {
      const sanitizedId = repoId.replace("/", "--");
      setActionError(null);
      let settled = false;
      try {
        await downloadAndConvertHfModel(repoId, (progress) => {
          if (settled) return;
          setConversionProgress(
            (prev) => new Map(prev).set(sanitizedId, progress)
          );
        });
        settled = true;
        setConversionProgress((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        onComplete?.();
      } catch (e) {
        settled = true;
        setConversionProgress((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        setActionError(e instanceof Error ? e.message : String(e));
      }
    },
    []
  );

  const removeHf = useCallback(
    async (repoId: string, onComplete?: () => void) => {
      const sanitizedId = repoId.replace("/", "--");
      setActionError(null);
      try {
        await deleteModel(sanitizedId);
        onComplete?.();
      } catch (e) {
        setActionError(e instanceof Error ? e.message : String(e));
      }
    },
    []
  );

  return {
    models,
    loading,
    error,
    actionError,
    clearActionError: () => setActionError(null),
    query,
    hasMore,
    search,
    loadMore,
    compatibilityCache,
    checkingCompatibility,
    checkCompatibility,
    downloads,
    downloadHf,
    convertHf,
    conversionProgress,
    removeHf,
  };
}

const Context = createContext<ReturnType<typeof useHuggingFaceStore> | null>(null);

export function HuggingFaceProvider({ children }: { children: ReactNode }) {
  return <Context.Provider value={useHuggingFaceStore()}>{children}</Context.Provider>;
}

export function useHuggingFaceModels() {
  return useContext(Context)!;
}
