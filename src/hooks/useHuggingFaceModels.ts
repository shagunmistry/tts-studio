import { useState, useEffect, useCallback, useRef } from "react";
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

export function useHuggingFaceModels() {
  const [models, setModels] = useState<HuggingFaceModel[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [hasMore, setHasMore] = useState(true);
  const offsetRef = useRef(0);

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
      setLoading(true);
      setError(null);
      try {
        const result = await searchHuggingFaceModels(
          searchQuery || undefined,
          offset,
          PAGE_SIZE
        );
        setModels((prev) =>
          append ? [...prev, ...result.models] : result.models
        );
        setHasMore(result.totalFetched >= PAGE_SIZE);
        offsetRef.current = offset + result.totalFetched;
      } catch (e) {
        setError(e instanceof Error ? e.message : String(e));
      } finally {
        setLoading(false);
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
      fetchModels(query, offsetRef.current, true);
    }
  }, [loading, hasMore, query, fetchModels]);

  const checkCompatibility = useCallback(async (repoId: string) => {
    setCheckingCompatibility((prev) => new Set(prev).add(repoId));
    try {
      const info = await checkHfModelCompatibility(repoId);
      setCompatibilityCache((prev) => new Map(prev).set(repoId, info));
    } catch (e) {
      setCompatibilityCache((prev) =>
        new Map(prev).set(repoId, {
          repoId,
          compatibility: "incompatible" as const,
          files: [],
          totalSizeBytes: 0,
        })
      );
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
      try {
        await downloadHfModel(repoId, (progress) => {
          setDownloads((prev) => new Map(prev).set(sanitizedId, progress));
        });
        setDownloads((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        onComplete?.();
      } catch (e) {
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
      try {
        await downloadAndConvertHfModel(repoId, (progress) => {
          setConversionProgress(
            (prev) => new Map(prev).set(sanitizedId, progress)
          );
        });
        setConversionProgress((prev) => {
          const next = new Map(prev);
          next.delete(sanitizedId);
          return next;
        });
        onComplete?.();
      } catch (e) {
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

  useEffect(() => {
    fetchModels("", 0, false);
  }, [fetchModels]);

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
