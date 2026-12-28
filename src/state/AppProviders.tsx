import type { ReactNode } from "react";
import { SettingsProvider } from "./settings";
import { ModelsProvider } from "./models";
import { HuggingFaceProvider } from "./huggingface";
import { SpeechProvider } from "./speech";
import { VoicesProvider } from "./voices";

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
