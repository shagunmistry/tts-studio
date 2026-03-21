import { BrowserRouter, Routes, Route, NavLink } from "react-router-dom";
import { Mic, Library, Settings, Sun, Moon } from "lucide-react";
import { useEffect } from "react";
import SynthesisPage from "./pages/SynthesisPage";
import ModelHubPage from "./pages/ModelHubPage";
import SettingsPage from "./pages/SettingsPage";
import { useSettings } from "./hooks/useSettings";

function Sidebar() {
  const { settings, update } = useSettings();

  const linkClass = ({ isActive }: { isActive: boolean }) =>
    `flex items-center gap-3 px-3 py-2 rounded-lg text-sm transition-colors ${
      isActive
        ? "bg-[hsl(var(--primary))] text-white"
        : "text-[hsl(var(--muted-foreground))] hover:text-[hsl(var(--foreground))] hover:bg-[hsl(var(--secondary))]"
    }`;

  useEffect(() => {
    if (settings) {
      document.documentElement.setAttribute("data-theme", settings.theme);
    }
  }, [settings?.theme]);

  const toggleTheme = () => {
    if (!settings) return;
    const newTheme = settings.theme === "dark" ? "light" : "dark";
    update({ ...settings, theme: newTheme });
  };

  return (
    <aside className="w-56 h-screen bg-[hsl(var(--card))] border-r border-[hsl(var(--border))] flex flex-col p-4" data-tauri-drag-region>
      <h1 className="text-lg font-bold mb-6 px-3 pt-2" data-tauri-drag-region>TTS Studio</h1>
      <nav className="flex flex-col gap-1">
        <NavLink to="/" className={linkClass}>
          <Mic size={18} /> Synthesis
        </NavLink>
        <NavLink to="/models" className={linkClass}>
          <Library size={18} /> Model Hub
        </NavLink>
        <NavLink to="/settings" className={linkClass}>
          <Settings size={18} /> Settings
        </NavLink>
      </nav>
      <div className="mt-auto pt-4">
        <button
          onClick={toggleTheme}
          className="flex items-center gap-3 px-3 py-2 rounded-lg text-sm text-[hsl(var(--muted-foreground))] hover:text-[hsl(var(--foreground))] hover:bg-[hsl(var(--secondary))] transition-colors w-full"
          title={settings?.theme === "dark" ? "Switch to light mode" : "Switch to dark mode"}
        >
          {settings?.theme === "dark" ? <Sun size={18} /> : <Moon size={18} />}
          {settings?.theme === "dark" ? "Light Mode" : "Dark Mode"}
        </button>
      </div>
    </aside>
  );
}

export default function App() {
  return (
    <BrowserRouter>
      <div className="flex h-screen">
        <Sidebar />
        <main className="flex-1 overflow-auto p-6">
          <Routes>
            <Route path="/" element={<SynthesisPage />} />
            <Route path="/models" element={<ModelHubPage />} />
            <Route path="/settings" element={<SettingsPage />} />
          </Routes>
        </main>
      </div>
    </BrowserRouter>
  );
}
