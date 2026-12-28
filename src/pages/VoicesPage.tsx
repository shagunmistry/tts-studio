import { useEffect, useState } from "react";
import { Loader2, Mic, Square, Trash2, Upload } from "lucide-react";
import PageHeader from "../components/PageHeader";
import { Button, ConfirmButton, EmptyState, Field, Group, Row, TextInput } from "../components/ui";
import { useVoices } from "../state/voices";

function Elapsed({ since }: { since: number }) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(timer);
  }, []);
  return (
    <p role="status" className="flex items-center gap-2 tabular-nums">
      <span className="size-2 animate-pulse rounded-full bg-destructive" />
      Recording {Math.max(0, Math.floor((now - since) / 1000))}s
      <span className="text-muted-foreground">· aim for 5–15 seconds</span>
    </p>
  );
}

export default function VoicesPage() {
  const {
    voices, name, setName, transcript, setTranscript, nextScript, recordingSince, busy, loadFailed,
    refresh, toggleRecording, importFile, remove,
  } = useVoices();
  const recording = recordingSince !== null;
  const ready = Boolean(name.trim() && transcript.trim());

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <>
      <PageHeader title="Voices" />
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        <div className="mx-auto max-w-2xl space-y-6">
          <section>
            <h2 className="mb-2 font-semibold">My voices</h2>
            {voices?.length ? (
              <Group>
                {voices.map((voice) => (
                  <Row
                    key={voice.id}
                    title={voice.name}
                    detail={`${voice.seconds}s`}
                    actions={
                      <ConfirmButton
                        label={<Trash2 size={14} aria-label={`Delete ${voice.name}`} />}
                        disabled={busy}
                        onConfirm={() => remove(voice.id)}
                      />
                    }
                  />
                ))}
              </Group>
            ) : (
              <div className="rounded-lg border border-dashed border-border">
                <EmptyState title={voices ? "No voices yet" : loadFailed ? "Voices unavailable" : "Loading…"}>
                  {voices && "Record one below and it appears in Speak."}
                </EmptyState>
              </div>
            )}
          </section>

          <section className="space-y-3">
            <h2 className="font-semibold">New voice</h2>
            <p className="text-muted-foreground">
              Record 5–15 seconds in a quiet room. You can swap in names you say often. The text
              must match your clip exactly. Saving under an existing name replaces that voice. Only
              clone a voice you have permission to use.
            </p>
            <Field label="Voice name">
              <TextInput value={name} onChange={(e) => setName(e.target.value)} />
            </Field>
            <Field label="Read this aloud (or type what your audio file says)">
              <textarea
                className="h-32 w-full resize-none rounded-md border border-border bg-card p-3 text-base leading-relaxed"
                value={transcript}
                onChange={(e) => setTranscript(e.target.value)}
              />
            </Field>
            <Button disabled={busy || recording} onClick={nextScript}>
              Try another script
            </Button>
            {recording && <Elapsed since={recordingSince} />}
            <div className="flex gap-2">
              <Button variant="primary" disabled={busy || !ready} onClick={toggleRecording}>
                {busy ? <Loader2 size={14} className="animate-spin" /> : recording ? <Square size={13} /> : <Mic size={14} />}
                {recording ? "Stop and save" : "Record"}
              </Button>
              <Button disabled={busy || recording || !ready} onClick={importFile}>
                <Upload size={14} /> Use an audio file
              </Button>
            </div>
          </section>
        </div>
      </div>
    </>
  );
}
