import type { ReactNode } from "react";
import { SettingsContext, useSettingsStore } from "./settings";
import { ModelsContext, useModelsStore } from "./models";
import { HuggingFaceContext, useHuggingFaceStore } from "./huggingface";
import { SpeechContext, useSpeechStore } from "./speech";
import { VoicesContext, useVoicesStore } from "./voices";

// The providers live here, apart from the hooks, so that Vite can hot reload both.
function SettingsProvider({ children }: { children: ReactNode }) {
  return <SettingsContext.Provider value={useSettingsStore()}>{children}</SettingsContext.Provider>;
}

function ModelsProvider({ children }: { children: ReactNode }) {
  return <ModelsContext.Provider value={useModelsStore()}>{children}</ModelsContext.Provider>;
}

function HuggingFaceProvider({ children }: { children: ReactNode }) {
  return <HuggingFaceContext.Provider value={useHuggingFaceStore()}>{children}</HuggingFaceContext.Provider>;
}

function SpeechProvider({ children }: { children: ReactNode }) {
  return <SpeechContext.Provider value={useSpeechStore()}>{children}</SpeechContext.Provider>;
}

function VoicesProvider({ children }: { children: ReactNode }) {
  return <VoicesContext.Provider value={useVoicesStore()}>{children}</VoicesContext.Provider>;
}

export default function AppProviders({ children }: { children: ReactNode }) {
  return (
    <SettingsProvider>
      <ModelsProvider>
        <HuggingFaceProvider>
          <SpeechProvider>
            <VoicesProvider>{children}</VoicesProvider>
          </SpeechProvider>
        </HuggingFaceProvider>
      </ModelsProvider>
    </SettingsProvider>
  );
}
