import { useSettings } from "../hooks/useSettings";
import { Loader2, Sun, Moon } from "lucide-react";

export default function SettingsPage() {
  const { settings, loading, update } = useSettings();

  if (loading || !settings) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2 className="animate-spin text-[hsl(var(--muted-foreground))]" size={32} />
      </div>
    );
  }

  return (
    <div className="max-w-xl space-y-6">
      <h2 className="text-2xl font-bold">Settings</h2>

      <div className="bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg p-4 space-y-4">
        <div>
          <label className="block text-sm font-medium mb-2">Theme</label>
          <div className="flex gap-2">
            <button
              onClick={() => update({ ...settings, theme: "dark" })}
              className={`flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
                settings.theme === "dark"
                  ? "bg-[hsl(var(--primary))] text-white"
                  : "bg-[hsl(var(--secondary))] text-[hsl(var(--muted-foreground))] hover:text-[hsl(var(--foreground))]"
              }`}
            >
              <Moon size={16} /> Dark
            </button>
            <button
              onClick={() => update({ ...settings, theme: "light" })}
              className={`flex items-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-colors ${
                settings.theme === "light"
                  ? "bg-[hsl(var(--primary))] text-white"
                  : "bg-[hsl(var(--secondary))] text-[hsl(var(--muted-foreground))] hover:text-[hsl(var(--foreground))]"
              }`}
            >
              <Sun size={16} /> Light
            </button>
          </div>
        </div>

        <div>
          <label className="block text-sm font-medium mb-1">Models Directory</label>
          <input
            type="text"
            value={settings.models_dir}
            readOnly
            className="w-full bg-[hsl(var(--secondary))] border border-[hsl(var(--border))] rounded-lg px-3 py-2 text-sm opacity-70"
          />
          <p className="text-xs text-[hsl(var(--muted-foreground))] mt-1">
            Where downloaded models are stored
          </p>
        </div>

        <div>
          <label className="block text-sm font-medium mb-1">
            Default Speed: {settings.default_speed.toFixed(1)}x
          </label>
          <input
            type="range"
            min="0.5"
            max="2.0"
            step="0.1"
            value={settings.default_speed}
            onChange={(e) =>
              update({ ...settings, default_speed: parseFloat(e.target.value) })
            }
            className="w-full accent-[hsl(var(--primary))]"
          />
        </div>

        <div>
          <label className="block text-sm font-medium mb-1">Export Format</label>
          <select
            value={settings.default_export_format}
            disabled
            className="w-full bg-[hsl(var(--secondary))] border border-[hsl(var(--border))] rounded-lg px-3 py-2 text-sm"
          >
            <option value="wav">WAV</option>
          </select>
          <p className="text-xs text-[hsl(var(--muted-foreground))] mt-1">
            More formats coming soon
          </p>
        </div>
      </div>
    </div>
  );
}
