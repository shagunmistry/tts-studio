import { Loader2 } from "lucide-react";
import { Field, Select, Slider } from "./ui";
import { useModels } from "../state/models";
import { useSpeech } from "../state/speech";

export default function Inspector() {
  const { installed } = useModels();
  const { modelId, selectModel, voiceId, setVoiceId, speed, setSpeed, loadingModel } = useSpeech();
  const model = installed.find((m) => m.id === modelId);
  const voices = model?.voices ?? [];

  return (
    <aside
      aria-label="Voice settings"
      className="w-[260px] shrink-0 space-y-4 overflow-y-auto border-l border-border bg-card p-4"
    >
      <Field label="Model">
        <Select aria-label="Model" value={modelId} disabled={loadingModel} onChange={(e) => selectModel(e.target.value)}>
          <option value="">Select a model…</option>
          {installed.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </Select>
      </Field>
      {loadingModel && (
        <p role="status" className="flex items-center gap-1.5 text-muted-foreground">
          <Loader2 size={13} className="animate-spin" /> Loading model…
        </p>
      )}
      <Field label="Voice">
        <Select
          aria-label="Voice"
          value={voiceId}
          disabled={loadingModel || !voices.length}
          onChange={(e) => setVoiceId(e.target.value)}
        >
          <option value="">Select a voice…</option>
          {voices.map((v) => (
            <option key={v.id} value={v.id}>
              {v.name} ({v.language})
            </option>
          ))}
        </Select>
      </Field>
      {model?.engine !== "clone" && (
        <Slider
          label="Speed"
          value={speed}
          min={0.5}
          max={2}
          step={0.1}
          onChange={setSpeed}
          format={(n) => `${n.toFixed(1)}×`}
        />
      )}
    </aside>
  );
}
