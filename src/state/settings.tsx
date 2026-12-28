import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import type { AppSettings } from "../types/settings";
import * as settingsApi from "../api/settings";

function useSettingsStore() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    settingsApi
      .getSettings()
      .then(setSettings)
      .catch((e) => setError(String(e)))
      .finally(() => setLoading(false));
  }, []);

  useEffect(() => {
    if (settings) document.documentElement.setAttribute("data-theme", settings.theme);
  }, [settings?.theme]);

  const update = useCallback(async (next: AppSettings) => {
    setSettings(next);
    setError(null);
    try {
      await settingsApi.updateSettings(next);
    } catch (e) {
      setError(`Could not save settings: ${e}`);
    }
  }, []);

  return { settings, loading, error, clearError: () => setError(null), update };
}

const Context = createContext<ReturnType<typeof useSettingsStore> | null>(null);

export function SettingsProvider({ children }: { children: ReactNode }) {
  return <Context.Provider value={useSettingsStore()}>{children}</Context.Provider>;
}

export function useSettings() {
  return useContext(Context)!;
}
