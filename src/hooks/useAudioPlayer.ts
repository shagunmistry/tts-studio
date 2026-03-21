import { useState, useCallback } from "react";
import * as audioApi from "../api/audio";

export function useAudioPlayer() {
  const [playing, setPlaying] = useState(false);

  const play = useCallback(async () => {
    setPlaying(true);
    try {
      await audioApi.playAudio();
    } finally {
      setPlaying(false);
    }
  }, []);

  const stop = useCallback(async () => {
    await audioApi.stopAudio();
    setPlaying(false);
  }, []);

  const exportFile = useCallback(async (path: string) => {
    await audioApi.exportAudio(path);
  }, []);

  return { playing, play, stop, exportFile };
}
