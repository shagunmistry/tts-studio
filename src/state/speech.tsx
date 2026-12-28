import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import * as synthesisApi from "../api/synthesis";
import * as audioApi from "../api/audio";
import type { SynthesisParams, SynthesisResult } from "../types/synthesis";
import { useModels } from "./models";
import { useSettings } from "./settings";

function useSpeechStore() {
  const { installed, loading: modelsLoading } = useModels();
  const { settings } = useSettings();

  const [text, setText] = useState("");
  const [modelId, setModelId] = useState("");
  const [voiceId, setVoiceId] = useState("");
  const [speedChoice, setSpeed] = useState<number | null>(null);
  const [loadingModel, setLoadingModel] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [result, setResult] = useState<SynthesisResult | null>(null);
  const [made, setMade] = useState<SynthesisParams | null>(null);
  const [error, setError] = useState<string | null>(null);

  /** The model the backend holds; "" when none. */
  const loadedRef = useRef("");
  /** Numbers each request, so that answers to older ones are dropped. */
  const requestRef = useRef(0);

  const speed = speedChoice ?? settings?.default_speed ?? 1.0;
  const model = installed.find((m) => m.id === modelId);

  const selectModel = useCallback(
    async (id: string) => {
      setModelId(id);
      setVoiceId("");
      setError(null);
      if (!id) return;
      const firstVoice = installed.find((m) => m.id === id)?.voices[0]?.id ?? "";
      if (loadedRef.current !== id) {
        setLoadingModel(true);
        try {
          if (loadedRef.current) {
            loadedRef.current = "";
            await synthesisApi.unloadModel();
          }
          await synthesisApi.loadModel(id);
          loadedRef.current = id;
        } catch (e) {
          // Cleared so that picking any model again tries to load it.
          setModelId("");
          setError(String(e));
          return;
        } finally {
          setLoadingModel(false);
        }
      }
      setVoiceId(firstVoice);
    },
    [installed]
  );

  // A model or voice can be deleted from another page.
  useEffect(() => {
    if (modelsLoading || loadingModel || !modelId) return;
    if (!model) {
      requestRef.current++;
      loadedRef.current = "";
      audioApi.stopAudio().catch((e) => setError(String(e)));
      synthesisApi.unloadModel().catch((e) => setError(String(e)));
      setModelId("");
      setVoiceId("");
      setResult(null);
      setMade(null);
      setGenerating(false);
      setStopping(false);
    } else if (voiceId && !model.voices.some((v) => v.id === voiceId)) {
      setVoiceId(model.voices[0]?.id ?? "");
    }
  }, [installed, modelsLoading, loadingModel, modelId, voiceId]);

  const canGenerate = Boolean(text.trim() && model && voiceId) && !loadingModel && !generating;

  const generate = useCallback(async () => {
    if (!canGenerate) return;
    const request = ++requestRef.current;
    const params = { model_id: modelId, voice_id: voiceId, text, speed };
    setGenerating(true);
    setError(null);
    setResult(null);
    try {
      const made = await synthesisApi.synthesize(params);
      if (request !== requestRef.current) return;
      setMade(params);
      setResult(made);
    } catch (e) {
      if (request !== requestRef.current) return;
      setError(String(e));
      audioApi.stopAudio().catch(() => {});
    } finally {
      if (request === requestRef.current) {
        setGenerating(false);
        setStopping(false);
      }
    }
  }, [canGenerate, modelId, voiceId, text, speed]);

  const attempt = useCallback(async (action: () => Promise<unknown>) => {
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const stop = useCallback(() => {
    if (generating) setStopping(true);
    return attempt(audioApi.stopAudio);
  }, [attempt, generating]);
  const replay = useCallback(() => attempt(audioApi.playAudio), [attempt]);
  const exportWav = useCallback(
    () =>
      attempt(async () => {
        const path = await save({ filters: [{ name: "WAV Audio", extensions: ["wav"] }] });
        if (path) await audioApi.exportAudio(path);
      }),
    [attempt]
  );
  const clearError = useCallback(() => setError(null), []);

  const stale =
    result !== null &&
    made !== null &&
    (text !== made.text ||
      modelId !== made.model_id ||
      voiceId !== made.voice_id ||
      (model?.engine !== "clone" && speed !== made.speed));

  return {
    text, setText,
    modelId, selectModel,
    voiceId, setVoiceId,
    speed, setSpeed,
    loadingModel, generating, stopping, result, stale, canGenerate,
    error, clearError,
    generate, stop, replay, exportWav,
  };
}

const Context = createContext<ReturnType<typeof useSpeechStore> | null>(null);

export function SpeechProvider({ children }: { children: ReactNode }) {
  return <Context.Provider value={useSpeechStore()}>{children}</Context.Provider>;
}

export function useSpeech() {
  return useContext(Context)!;
}
