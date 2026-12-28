import { Loader2 } from "lucide-react";
import PageHeader from "../components/PageHeader";
import { Group, Row, Segmented, Slider } from "../components/ui";
import { useSettings } from "../state/settings";

export default function SettingsPage() {
  const { settings, loading, update } = useSettings();

  return (
    <>
      <PageHeader title="Settings" />
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        <div className="mx-auto max-w-xl space-y-3">
          {loading && (
            <div role="status" aria-label="Loading" className="flex justify-center py-10">
              <Loader2 size={20} className="animate-spin text-muted-foreground" />
            </div>
          )}
          {settings && (
            <Group>
              <Row
                title="Appearance"
                actions={
                  <Segmented
                    label="Appearance"
                    options={[
                      { value: "dark", label: "Dark" },
                      { value: "light", label: "Light" },
                    ]}
                    value={settings.theme}
                    onChange={(theme) => update({ ...settings, theme })}
                  />
                }
              />
              <Row
                title="Default speed"
                detail="Used in Speak until you move its slider."
                actions={
                  <div className="w-48">
                    <Slider
                      label="Speed"
                      value={settings.default_speed}
                      min={0.5}
                      max={2}
                      step={0.1}
                      onChange={(default_speed) => update({ ...settings, default_speed })}
                      format={(n) => `${n.toFixed(1)}×`}
                    />
                  </div>
                }
              />
              <Row title="Models folder">
                <p className="selectable mt-1 break-all font-mono text-[11px] text-muted-foreground">
                  {settings.models_dir}
                </p>
              </Row>
              <Row title="Export format" actions={<span className="text-muted-foreground">WAV</span>} />
            </Group>
          )}
        </div>
      </div>
    </>
  );
}
