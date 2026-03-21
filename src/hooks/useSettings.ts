import { useState, useEffect, useCallback } from "react";
import type { AppSettings } from "../types/settings";
import * as settingsApi from "../api/settings";

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    settingsApi.getSettings().then((s) => {
      setSettings(s);
      setLoading(false);
    });
  }, []);

  const update = useCallback(async (newSettings: AppSettings) => {
    await settingsApi.updateSettings(newSettings);
    setSettings(newSettings);
  }, []);

  return { settings, loading, update };
}
