import { Download, Loader2, Play, RotateCcw, Square } from "lucide-react";
import { Button } from "./ui";
import { useSpeech } from "../state/speech";

const clock = (secs: number) => {
  const total = Math.round(secs);
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
};

export default function TransportBar() {
  const { generating, stopping, result, stale, canGenerate, generate, stop, replay, exportWav } = useSpeech();
  // Stopping before the first sound leaves nothing to replay or export.
  const audio = result && result.duration_secs > 0 ? result : null;
  const notes = [
    result && !result.complete && (audio ? "Stopped early" : "Stopped before any audio"),
    audio && stale && "Changed since this audio",
  ]
    .filter(Boolean)
    .join(" · ");

  return (
    <footer className="flex h-14 shrink-0 items-center gap-2 border-t border-border bg-card px-4">
      <Button variant="primary" disabled={!canGenerate} onClick={generate} title="Generate (⌘↩)">
        {generating ? <Loader2 size={14} className="animate-spin" /> : <Play size={14} />}
        {stopping ? "Stopping…" : generating ? "Generating…" : "Generate"}
      </Button>
      <Button disabled={stopping || (!generating && !audio)} onClick={stop} title="Stop (Esc)">
        <Square size={13} /> Stop
      </Button>
      <p role="status" className="min-w-0 flex-1 truncate text-right text-muted-foreground" title={notes}>
        {notes}
      </p>
      {audio && (
        <>
          <span
            className="tabular-nums"
            title={`First audio after ${audio.first_audio_secs.toFixed(2)}s · ${audio.sample_rate} Hz`}
          >
            {clock(audio.duration_secs)}
          </span>
          <Button variant="ghost" onClick={replay}>
            <RotateCcw size={14} /> Replay
          </Button>
          <Button onClick={exportWav}>
            <Download size={14} /> Export
          </Button>
        </>
      )}
    </footer>
  );
}
