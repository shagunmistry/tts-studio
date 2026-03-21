import { useState, useCallback } from "react";
import type { SynthesisParams, SynthesisResult } from "../types/synthesis";
import * as synthesisApi from "../api/synthesis";

export function useSynthesis() {
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<SynthesisResult | null>(null);
  const [loadedModelId, setLoadedModelId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const loadModel = useCallback(async (modelId: string) => {
    if (loadedModelId === modelId) return;
    setLoading(true);
    setError(null);
    try {
      if (loadedModelId) await synthesisApi.unloadModel();
      await synthesisApi.loadModel(modelId);
      setLoadedModelId(modelId);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [loadedModelId]);

  const synthesize = useCallback(async (params: SynthesisParams) => {
    setLoading(true);
    setError(null);
    try {
      const res = await synthesisApi.synthesize(params);
      setResult(res);
      return res;
    } catch (e) {
      setError(String(e));
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  return { loading, result, loadedModelId, error, loadModel, synthesize };
}
