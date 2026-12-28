import { NavLink } from "react-router-dom";
import { AudioLines, Library, Mic, Moon, Settings, Sun } from "lucide-react";
import { useSettings } from "../state/settings";
import { useModels } from "../state/models";
import { useHuggingFaceModels } from "../state/huggingface";

export const PAGES = [
  { path: "/", label: "Speak", icon: AudioLines },
  { path: "/voices", label: "Voices", icon: Mic },
  { path: "/models", label: "Models", icon: Library },
  { path: "/settings", label: "Settings", icon: Settings },
];

export default function Sidebar() {
  const { settings, update } = useSettings();
  const { downloads } = useModels();
  const hf = useHuggingFaceModels();
  const busy = downloads.size + hf.downloads.size + hf.conversionProgress.size;
  const dark = settings?.theme !== "light";

  return (
    <aside className="flex w-[200px] shrink-0 flex-col border-r border-border bg-sidebar px-2 pb-2">
      {/* Room for the window buttons. */}
      <div data-tauri-drag-region className="h-[52px] shrink-0" />
      <nav className="flex flex-col gap-0.5">
        {PAGES.map(({ path, label, icon: Icon }, index) => (
          <NavLink
            key={path}
            to={path}
            title={`${label} (⌘${index + 1})`}
            className={({ isActive }) =>
              `flex h-7 items-center gap-2 rounded-md px-2 ${
                isActive ? "bg-primary text-primary-foreground" : "hover:bg-secondary"
              }`
            }
          >
            <Icon size={15} />
            <span className="flex-1">{label}</span>
            {path === "/models" && busy > 0 && (
              <span
                aria-label={`${busy} downloading`}
                className="rounded-full bg-secondary px-1.5 text-[11px] tabular-nums text-foreground"
              >
                {busy}
              </span>
            )}
          </NavLink>
        ))}
      </nav>
      <div data-tauri-drag-region className="flex-1" />
      <button
        type="button"
        disabled={!settings}
        onClick={() => settings && update({ ...settings, theme: dark ? "light" : "dark" })}
        className="flex h-7 items-center gap-2 rounded-md px-2 text-muted-foreground hover:bg-secondary hover:text-foreground"
      >
        {dark ? <Sun size={15} /> : <Moon size={15} />}
        {dark ? "Light mode" : "Dark mode"}
      </button>
    </aside>
  );
}
