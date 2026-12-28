import { useEffect } from "react";
import { BrowserRouter, Route, Routes, useNavigate } from "react-router-dom";
import Errors from "./components/Errors";
import Sidebar, { PAGES } from "./components/Sidebar";
import SpeakPage from "./pages/SpeakPage";
import VoicesPage from "./pages/VoicesPage";
import ModelsPage from "./pages/ModelsPage";
import SettingsPage from "./pages/SettingsPage";

/** ⌘1–⌘4 switch pages. */
function PageShortcuts() {
  const navigate = useNavigate();
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const page = e.metaKey ? PAGES[Number(e.key) - 1] : undefined;
      if (!page) return;
      e.preventDefault();
      navigate(page.path);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [navigate]);
  return null;
}

export default function App() {
  return (
    <BrowserRouter>
      <PageShortcuts />
      <div className="flex h-screen">
        <Sidebar />
        <main className="flex min-w-0 flex-1 flex-col">
          <Routes>
            <Route path="/" element={<SpeakPage />} />
            <Route path="/voices" element={<VoicesPage />} />
            <Route path="/models" element={<ModelsPage />} />
            <Route path="/settings" element={<SettingsPage />} />
          </Routes>
          <Errors />
        </main>
      </div>
    </BrowserRouter>
  );
}
