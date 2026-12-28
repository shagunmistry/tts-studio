import { createContext, useCallback, useContext, useEffect, useState } from "react";
import type { AppSettings } from "../types/settings";
import * as settingsApi from "../api/settings";

export function useSettingsStore() {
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

export const SettingsContext = createContext<ReturnType<typeof useSettingsStore> | null>(null);

export function useSettings() {
  return useContext(SettingsContext)!;
}
