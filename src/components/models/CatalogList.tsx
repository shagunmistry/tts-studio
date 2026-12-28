import { Download } from "lucide-react";
import { Button, EmptyState, Group, ProgressBar, Row } from "../ui";
import { useModels } from "../../state/models";
import { describe, matches } from "./describe";

export default function CatalogList({ query }: { query: string }) {
  const { available, installed, downloads, download } = useModels();
  const installedIds = new Set(installed.map((m) => m.id));
  const remaining = available.filter((m) => !installedIds.has(m.id));
  const shown = remaining.filter((m) => matches(m, query));

  if (!shown.length) {
    return <EmptyState title={remaining.length ? "No matches" : "Every catalog model is installed"} />;
  }
  return (
    <Group>
      {shown.map((model) => {
        const progress = downloads.get(model.id);
        const pct = progress?.total_bytes
          ? Math.round((progress.downloaded_bytes / progress.total_bytes) * 100)
          : undefined;
        return (
          <Row
            key={model.id}
            title={model.name}
            detail={<span title={model.description}>{describe(model)}</span>}
            actions={
              <Button disabled={!!progress} onClick={() => download(model.id)}>
                <Download size={14} /> {progress ? "Downloading" : "Download"}
              </Button>
            }
          >
            {progress && (
              <ProgressBar pct={pct} label={progress.file_name ? `${progress.file_name} · ${pct ?? 0}%` : "Starting…"} />
            )}
          </Row>
        );
      })}
    </Group>
  );
}
