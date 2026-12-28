import { createContext, useCallback, useContext, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import * as voicesApi from "../api/voices";
import { useModels } from "./models";

/** Held above the pages so that a recording is not lost by switching away. */
export function useVoicesStore() {
  const { refresh: refreshModels } = useModels();
  const [voices, setVoices] = useState<voicesApi.Voice[] | null>(null);
  const [name, setName] = useState("My Voice");
  const [transcript, setTranscript] = useState("");
  const [scripts, setScripts] = useState<string[]>([]);
  const [recordingSince, setRecordingSince] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [loadFailed, setLoadFailed] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const run = useCallback(async (action: () => Promise<unknown>) => {
    setBusy(true);
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }, []);

  const fetchVoices = useCallback(async () => {
    const data = await voicesApi.listVoices();
    setVoices(data.voices);
    setLoadFailed(false);
    setScripts(data.scripts);
    setTranscript((current) => current || data.scripts[0]);
  }, []);

  // Anything that is not one of the scripts is replaced by the first.
  const nextScript = () =>
    setTranscript((current) => scripts[(scripts.indexOf(current) + 1) % scripts.length] ?? current);

  const changed = useCallback(
    async () => {
      await fetchVoices();
      await refreshModels();
    },
    [fetchVoices, refreshModels]
  );

  // Not through `run`: that would clear an error nobody has seen yet.
  const refresh = useCallback(
    () =>
      fetchVoices().catch((e) => {
        setError(String(e));
        setLoadFailed(true);
      }),
    [fetchVoices]
  );

  const toggleRecording = () =>
    run(async () => {
      if (recordingSince === null) {
        await voicesApi.startRecording();
        setRecordingSince(Date.now());
        return;
      }
      setRecordingSince(null);
      await voicesApi.saveRecording(name, transcript);
      await changed();
    });

  const importFile = () =>
    run(async () => {
      const path = await open({
        filters: [{ name: "Audio", extensions: ["wav", "m4a", "mp3", "aiff", "flac"] }],
      });
      if (!path) return;
      await voicesApi.addVoiceFromFile(name, path, transcript);
      await changed();
    });

  const remove = (id: string) =>
    run(async () => {
      await voicesApi.deleteVoice(id);
      await changed();
    });

  return {
    voices, name, setName, transcript, setTranscript, nextScript, recordingSince, busy, loadFailed,
    error,
    clearError: () => setError(null),
    refresh, toggleRecording, importFile, remove,
  };
}

export const VoicesContext = createContext<ReturnType<typeof useVoicesStore> | null>(null);

export function useVoices() {
  return useContext(VoicesContext)!;
}
