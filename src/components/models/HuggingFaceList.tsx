import { useEffect, useState } from "react";
import { Check, Copy, Download, Loader2, RefreshCw, Shield, Trash2 } from "lucide-react";
import { Banner, Button, ConfirmButton, EmptyState, Group, ProgressBar, Row } from "../ui";
import { useModels } from "../../state/models";
import { useHuggingFaceModels } from "../../state/huggingface";
import { useSpeech } from "../../state/speech";
import type { HfModelInfo, HuggingFaceModel } from "../../types/model";

const labels: Record<HfModelInfo["compatibility"], string> = {
  piper: "Piper compatible",
  kokoro: "Kokoro compatible",
  onnx_unknown: "ONNX, unknown engine",
  convertible: "Convertible to ONNX",
  incompatible: "Incompatible",
};

const count = (n: number) =>
  n >= 1_000_000 ? `${(n / 1_000_000).toFixed(1)}M` : n >= 1_000 ? `${(n / 1_000).toFixed(1)}k` : String(n);

const size = (bytes: number) =>
  bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : bytes >= 1e6 ? `${Math.round(bytes / 1e6)} MB` : `${Math.round(bytes / 1e3)} KB`;

function CopyLink({ url }: { url: string }) {
  const [state, setState] = useState<"idle" | "copied" | "failed">("idle");
  useEffect(() => {
    if (state === "idle") return;
    const timer = setTimeout(() => setState("idle"), 2000);
    return () => clearTimeout(timer);
  }, [state]);
  return (
    <Button
      variant="ghost"
      title={url}
      onClick={() =>
        navigator.clipboard.writeText(url).then(
          () => setState("copied"),
          () => setState("failed")
        )
      }
    >
      {state === "copied" ? <Check size={14} /> : <Copy size={14} />}
      {state === "copied" ? "Copied" : state === "failed" ? "Copy failed" : "Copy link"}
    </Button>
  );
}

function HfRow({ model }: { model: HuggingFaceModel }) {
  const { installed, refresh } = useModels();
  const hf = useHuggingFaceModels();
  const speech = useSpeech();
  const id = model.repoId.replace("/", "--");
  const info = hf.compatibilityCache.get(model.repoId);
  const checking = hf.checkingCompatibility.has(model.repoId);
  const download = hf.downloads.get(id);
  const conversion = hf.conversionProgress.get(id);
  const converting = !!conversion && !["completed", "failed"].includes(conversion.stage);
  const downloading = download?.status === "downloading";
  const pct = download?.total_bytes
    ? Math.round((download.downloaded_bytes / download.total_bytes) * 100)
    : undefined;

  let action;
  if (installed.some((m) => m.id === id)) {
    action = (
      <ConfirmButton
        label={
          <>
            <Trash2 size={14} /> Remove
          </>
        }
        confirmLabel="Remove?"
        disabled={speech.generating && speech.modelId === id}
        onConfirm={() => hf.removeHf(model.repoId, refresh)}
      />
    );
  } else if (!info) {
    action = (
      <Button disabled={checking} onClick={() => hf.checkCompatibility(model.repoId)}>
        {checking ? <Loader2 size={14} className="animate-spin" /> : <Shield size={14} />}
        {checking ? "Checking…" : "Check"}
      </Button>
    );
  } else if (info.compatibility === "piper" || info.compatibility === "kokoro") {
    action = (
      <Button disabled={downloading} onClick={() => hf.downloadHf(model.repoId, refresh)}>
        <Download size={14} /> {downloading ? "Downloading" : "Download"}
      </Button>
    );
  } else if (info.compatibility === "convertible") {
    action = (
      <Button disabled={converting} onClick={() => hf.convertHf(model.repoId, refresh)}>
        <RefreshCw size={14} className={converting ? "animate-spin" : ""} />
        {converting ? "Converting" : "Convert and download"}
      </Button>
    );
  }

  return (
    <Row
      title={<span title={model.repoId}>{model.repoId}</span>}
      detail={[
        info && labels[info.compatibility],
        info?.totalSizeBytes ? size(info.totalSizeBytes) : null,
        `${count(model.downloads)} downloads`,
        `${count(model.likes)} likes`,
        model.libraryName,
        model.tags.slice(0, 5).join(", "),
      ]
        .filter(Boolean)
        .join(" · ")}
      actions={
        <>
          <CopyLink url={model.url} />
          {action}
        </>
      }
    >
      {downloading && <ProgressBar pct={pct} label={download.file_name ? `${download.file_name} · ${pct ?? 0}%` : "Starting…"} />}
      {converting && <ProgressBar pct={conversion.progressPct} label={conversion.message} />}
    </Row>
  );
}

export default function HuggingFaceList({ query }: { query: string }) {
  const hf = useHuggingFaceModels();

  useEffect(() => {
    if (query === hf.query) return;
    const timer = setTimeout(() => hf.search(query), hf.query === null ? 0 : 400);
    return () => clearTimeout(timer);
  }, [query, hf.query, hf.search]);

  // Try a failed search again when the list is opened again.
  useEffect(() => {
    if (hf.error) hf.search(query);
  }, []);

  return (
    <div className="space-y-3">
      {hf.error && (
        <Banner tone="error">
          {hf.error}{" "}
          <button type="button" className="rounded underline" onClick={() => hf.search(query)}>
            Retry
          </button>
        </Banner>
      )}
      {hf.models.length > 0 && (
        <Group>
          {hf.models.map((model) => (
            <HfRow key={model.repoId} model={model} />
          ))}
        </Group>
      )}
      {hf.loading && (
        <div role="status" aria-label="Loading" className="flex justify-center py-4">
          <Loader2 size={20} className="animate-spin text-muted-foreground" />
        </div>
      )}
      {!hf.loading && hf.hasMore && hf.models.length > 0 && (
        <div className="flex justify-center">
          <Button onClick={hf.loadMore}>Load more</Button>
        </div>
      )}
      {!hf.loading && !hf.error && hf.query !== null && hf.models.length === 0 && (
        <EmptyState title="No models found" />
      )}
    </div>
  );
}
