import { useState } from "react";
import { Play, Square, Download, Loader2 } from "lucide-react";
import { save } from "@tauri-apps/plugin-dialog";
import { useModels } from "../hooks/useModels";
import { useSynthesis } from "../hooks/useSynthesis";
import { useAudioPlayer } from "../hooks/useAudioPlayer";

export default function SynthesisPage() {
  const { installed } = useModels();
  const { loading: synthesizing, result, loadedModelId, error, loadModel, synthesize } = useSynthesis();
  const { playing, play, stop, exportFile } = useAudioPlayer();

  const [text, setText] = useState("");
  const [selectedModel, setSelectedModel] = useState("");
  const [selectedVoice, setSelectedVoice] = useState("");
  const [speed, setSpeed] = useState(1.0);

  const currentModel = installed.find((m) => m.id === selectedModel);
  const voices = currentModel?.voices ?? [];

  const handleModelChange = async (modelId: string) => {
    setSelectedModel(modelId);
    setSelectedVoice("");
    if (modelId) {
      await loadModel(modelId);
      const model = installed.find((m) => m.id === modelId);
      if (model?.voices.length) setSelectedVoice(model.voices[0].id);
    }
  };

  const handleSynthesize = async () => {
    if (!text.trim() || !selectedModel || !selectedVoice) return;
    await synthesize({ model_id: selectedModel, voice_id: selectedVoice, text, speed });
  };

  const handleExport = async () => {
    const path = await save({ filters: [{ name: "WAV Audio", extensions: ["wav"] }] });
    if (path) await exportFile(path);
  };

  return (
    <div className="max-w-3xl mx-auto space-y-6">
      <h2 className="text-2xl font-bold">Synthesis</h2>

      <textarea
        className="w-full h-40 bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg p-4 text-sm resize-none focus:outline-none focus:ring-2 focus:ring-[hsl(var(--ring))]"
        placeholder="Enter text to synthesize..."
        value={text}
        onChange={(e) => setText(e.target.value)}
      />

      <div className="grid grid-cols-2 gap-4">
        <div>
          <label className="block text-xs text-[hsl(var(--muted-foreground))] mb-1">Model</label>
          <select
            className="w-full bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[hsl(var(--ring))]"
            value={selectedModel}
            onChange={(e) => handleModelChange(e.target.value)}
          >
            <option value="">Select a model...</option>
            {installed.map((m) => (
              <option key={m.id} value={m.id}>{m.name}</option>
            ))}
          </select>
        </div>
        <div>
          <label className="block text-xs text-[hsl(var(--muted-foreground))] mb-1">Voice</label>
          <select
            className="w-full bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-[hsl(var(--ring))]"
            value={selectedVoice}
            onChange={(e) => setSelectedVoice(e.target.value)}
            disabled={!voices.length}
          >
            <option value="">Select a voice...</option>
            {voices.map((v) => (
              <option key={v.id} value={v.id}>{v.name} ({v.language})</option>
            ))}
          </select>
        </div>
      </div>

      <div>
        <label className="block text-xs text-[hsl(var(--muted-foreground))] mb-1">
          Speed: {speed.toFixed(1)}x
        </label>
        <input
          type="range"
          min="0.5"
          max="2.0"
          step="0.1"
          value={speed}
          onChange={(e) => setSpeed(parseFloat(e.target.value))}
          className="w-full accent-[hsl(var(--primary))]"
        />
      </div>

      {error && (
        <div className="bg-[hsl(var(--destructive))]/10 text-[hsl(var(--destructive))] px-4 py-2 rounded-lg text-sm">
          {error}
        </div>
      )}

      <div className="flex gap-3">
        <button
          onClick={handleSynthesize}
          disabled={synthesizing || !text.trim() || !selectedModel || !selectedVoice}
          className="flex items-center gap-2 px-4 py-2 bg-[hsl(var(--primary))] text-white rounded-lg text-sm font-medium disabled:opacity-50 hover:opacity-90 transition-opacity"
        >
          {synthesizing ? <Loader2 size={16} className="animate-spin" /> : <Play size={16} />}
          {synthesizing ? "Synthesizing..." : "Synthesize"}
        </button>

        {result && (
          <>
            <button
              onClick={playing ? stop : play}
              className="flex items-center gap-2 px-4 py-2 bg-[hsl(var(--secondary))] rounded-lg text-sm font-medium hover:opacity-90 transition-opacity"
            >
              {playing ? <Square size={16} /> : <Play size={16} />}
              {playing ? "Stop" : "Play"}
            </button>
            <button
              onClick={handleExport}
              className="flex items-center gap-2 px-4 py-2 bg-[hsl(var(--secondary))] rounded-lg text-sm font-medium hover:opacity-90 transition-opacity"
            >
              <Download size={16} /> Export WAV
            </button>
          </>
        )}
      </div>

      {result && (
        <p className="text-xs text-[hsl(var(--muted-foreground))]">
          Duration: {result.duration_secs.toFixed(2)}s | Sample rate: {result.sample_rate}Hz
        </p>
      )}
    </div>
  );
}
