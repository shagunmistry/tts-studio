import { Banner } from "./ui";
import { useModels } from "../state/models";
import { useHuggingFaceModels } from "../state/huggingface";
import { useSettings } from "../state/settings";
import { useSpeech } from "../state/speech";
import { useVoices } from "../state/voices";

/** Failed actions are reported here, whichever page is open when they fail. */
export default function Errors() {
  const models = useModels();
  const hf = useHuggingFaceModels();
  const settings = useSettings();
  const speech = useSpeech();
  const voices = useVoices();
  const shown = [
    { source: "speech", text: speech.error, dismiss: speech.clearError },
    { source: "voices", text: voices.error, dismiss: voices.clearError },
    { source: "models", text: models.error, dismiss: models.clearError },
    { source: "huggingface", text: hf.actionError, dismiss: hf.clearActionError },
    { source: "settings", text: settings.error, dismiss: settings.clearError },
  ].filter((e) => e.text);

  if (!shown.length) return null;
  return (
    <div className="max-h-40 shrink-0 space-y-2 overflow-y-auto border-t border-border px-4 py-2">
      {shown.map((e) => (
        <Banner key={e.source} tone="error" onDismiss={e.dismiss}>
          {e.text}
        </Banner>
      ))}
    </div>
  );
}
