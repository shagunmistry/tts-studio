import { useState, useEffect, useRef, useCallback } from "react";
import {
  Download,
  Trash2,
  Check,
  Loader2,
  ExternalLink,
  Search,
  Heart,
  Shield,
  ShieldCheck,
  ShieldAlert,
  ShieldX,
  RefreshCw,
} from "lucide-react";
import { useModels } from "../hooks/useModels";
import { useHuggingFaceModels } from "../hooks/useHuggingFaceModels";
import type {
  ModelManifest,
  DownloadProgress,
  ConversionProgress,
  HuggingFaceModel,
  HfModelInfo,
} from "../types/model";

function ModelCard({
  model,
  isInstalled,
  downloadProgress,
  onDownload,
  onDelete,
}: {
  model: ModelManifest;
  isInstalled: boolean;
  downloadProgress?: DownloadProgress;
  onDownload: () => void;
  onDelete: () => void;
}) {
  const isDownloading = downloadProgress?.status === "downloading";
  const progress = downloadProgress
    ? Math.round(
        (downloadProgress.downloaded_bytes / downloadProgress.total_bytes) * 100
      )
    : 0;

  return (
    <div className="bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg p-4 space-y-3">
      <div className="flex justify-between items-start">
        <div>
          <h3 className="font-semibold">{model.name}</h3>
          <p className="text-xs text-[hsl(var(--muted-foreground))] mt-1">
            {model.description}
          </p>
        </div>
        <span className="text-xs bg-[hsl(var(--secondary))] px-2 py-1 rounded">
          {model.engine}
        </span>
      </div>

      <div className="flex items-center gap-4 text-xs text-[hsl(var(--muted-foreground))]">
        <span>{model.size_mb} MB</span>
        <span>
          {model.voices.length} voice{model.voices.length !== 1 ? "s" : ""}
        </span>
        <span>{model.sample_rate / 1000}kHz</span>
      </div>

      {isDownloading && (
        <div className="w-full bg-[hsl(var(--secondary))] rounded-full h-2">
          <div
            className="bg-[hsl(var(--primary))] h-2 rounded-full transition-all"
            style={{ width: `${progress}%` }}
          />
        </div>
      )}

      <div className="flex gap-2">
        {isInstalled ? (
          <>
            <span className="flex items-center gap-1 text-xs text-green-400">
              <Check size={14} /> Installed
            </span>
            <button
              onClick={onDelete}
              className="ml-auto flex items-center gap-1 text-xs text-[hsl(var(--destructive))] hover:opacity-80"
            >
              <Trash2 size={14} /> Remove
            </button>
          </>
        ) : (
          <button
            onClick={onDownload}
            disabled={isDownloading}
            className="flex items-center gap-1 px-3 py-1.5 bg-[hsl(var(--primary))] text-white rounded text-xs font-medium disabled:opacity-50 hover:opacity-90 transition-opacity"
          >
            {isDownloading ? (
              <>
                <Loader2 size={14} className="animate-spin" /> {progress}%
              </>
            ) : (
              <>
                <Download size={14} /> Download
              </>
            )}
          </button>
        )}
      </div>
    </div>
  );
}

function formatCount(n: number): string {
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}

function formatBytes(bytes: number): string {
  if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toFixed(0)} MB`;
  if (bytes >= 1_000) return `${(bytes / 1_000).toFixed(0)} KB`;
  return `${bytes} B`;
}

function CompatibilityBadge({
  compatibility,
}: {
  compatibility: HfModelInfo["compatibility"];
}) {
  switch (compatibility) {
    case "piper":
      return (
        <span className="flex items-center gap-1 text-[10px] bg-green-500/20 text-green-400 px-1.5 py-0.5 rounded">
          <ShieldCheck size={10} /> Piper Compatible
        </span>
      );
    case "kokoro":
      return (
        <span className="flex items-center gap-1 text-[10px] bg-green-500/20 text-green-400 px-1.5 py-0.5 rounded">
          <ShieldCheck size={10} /> Kokoro Compatible
        </span>
      );
    case "onnx_unknown":
      return (
        <span className="flex items-center gap-1 text-[10px] bg-yellow-500/20 text-yellow-400 px-1.5 py-0.5 rounded">
          <ShieldAlert size={10} /> ONNX (Unknown Engine)
        </span>
      );
    case "convertible":
      return (
        <span className="flex items-center gap-1 text-[10px] bg-orange-500/20 text-orange-400 px-1.5 py-0.5 rounded">
          <RefreshCw size={10} /> Convertible to ONNX
        </span>
      );
    case "incompatible":
      return (
        <span className="flex items-center gap-1 text-[10px] bg-[hsl(var(--secondary))] text-[hsl(var(--muted-foreground))] px-1.5 py-0.5 rounded">
          <ShieldX size={10} /> Incompatible
        </span>
      );
  }
}

function HfModelCard({
  model,
  compatibility,
  isChecking,
  isInstalled,
  downloadProgress,
  conversionProgress,
  onCheckCompatibility,
  onDownload,
  onConvert,
  onRemove,
}: {
  model: HuggingFaceModel;
  compatibility?: HfModelInfo;
  isChecking: boolean;
  isInstalled: boolean;
  downloadProgress?: DownloadProgress;
  conversionProgress?: ConversionProgress;
  onCheckCompatibility: () => void;
  onDownload: () => void;
  onConvert: () => void;
  onRemove: () => void;
}) {
  const isDownloading = downloadProgress?.status === "downloading";
  const isConverting =
    conversionProgress &&
    (conversionProgress.stage === "downloading" ||
      conversionProgress.stage === "provisioning" ||
      conversionProgress.stage === "converting");
  const progress = downloadProgress
    ? Math.round(
        (downloadProgress.downloaded_bytes / downloadProgress.total_bytes) * 100
      )
    : 0;

  const canDownload =
    compatibility &&
    (compatibility.compatibility === "piper" ||
      compatibility.compatibility === "kokoro");
  const canConvert =
    compatibility && compatibility.compatibility === "convertible";

  return (
    <div className="bg-[hsl(var(--card))] border border-[hsl(var(--border))] rounded-lg p-4 space-y-3">
      <div className="flex justify-between items-start gap-2">
        <div className="min-w-0">
          <h3 className="font-semibold text-sm truncate">{model.repoId}</h3>
          {model.author && (
            <p className="text-xs text-[hsl(var(--muted-foreground))] mt-0.5">
              {model.author}
            </p>
          )}
        </div>
        <a
          href={model.url}
          target="_blank"
          rel="noopener noreferrer"
          className="shrink-0 text-[hsl(var(--muted-foreground))] hover:text-[hsl(var(--foreground))] transition-colors"
          title="Open on HuggingFace"
        >
          <ExternalLink size={14} />
        </a>
      </div>

      <div className="flex items-center gap-3 text-xs text-[hsl(var(--muted-foreground))]">
        <span className="flex items-center gap-1">
          <Download size={12} /> {formatCount(model.downloads)}
        </span>
        <span className="flex items-center gap-1">
          <Heart size={12} /> {formatCount(model.likes)}
        </span>
        {model.libraryName && (
          <span className="bg-[hsl(var(--secondary))] px-1.5 py-0.5 rounded">
            {model.libraryName}
          </span>
        )}
      </div>

      {model.tags.length > 0 && (
        <div className="flex flex-wrap gap-1">
          {model.tags.slice(0, 5).map((tag) => (
            <span
              key={tag}
              className="text-[10px] bg-[hsl(var(--secondary))] text-[hsl(var(--muted-foreground))] px-1.5 py-0.5 rounded"
            >
              {tag}
            </span>
          ))}
        </div>
      )}

      {/* Compatibility badge */}
      {compatibility && (
        <div className="flex items-center gap-2">
          <CompatibilityBadge compatibility={compatibility.compatibility} />
          {compatibility.totalSizeBytes > 0 && (
            <span className="text-[10px] text-[hsl(var(--muted-foreground))]">
              {formatBytes(compatibility.totalSizeBytes)}
            </span>
          )}
        </div>
      )}

      {/* Download progress */}
      {isDownloading && (
        <div className="w-full bg-[hsl(var(--secondary))] rounded-full h-2">
          <div
            className="bg-[hsl(var(--primary))] h-2 rounded-full transition-all"
            style={{ width: `${progress}%` }}
          />
        </div>
      )}

      {/* Conversion progress */}
      {isConverting && conversionProgress && (
        <div className="space-y-1">
          <div className="w-full bg-[hsl(var(--secondary))] rounded-full h-2">
            <div
              className="bg-orange-500 h-2 rounded-full transition-all"
              style={{ width: `${conversionProgress.progressPct}%` }}
            />
          </div>
          <p className="text-[10px] text-[hsl(var(--muted-foreground))]">
            {conversionProgress.message}
          </p>
        </div>
      )}

      {/* Action buttons */}
      <div className="flex gap-2 items-center">
        {isInstalled ? (
          <>
            <span className="flex items-center gap-1 text-xs text-green-400">
              <Check size={14} /> Installed
            </span>
            <button
              onClick={onRemove}
              className="ml-auto flex items-center gap-1 text-xs text-[hsl(var(--destructive))] hover:opacity-80"
            >
              <Trash2 size={14} /> Remove
            </button>
          </>
        ) : !compatibility ? (
          <button
            onClick={onCheckCompatibility}
            disabled={isChecking}
            className="flex items-center gap-1 px-3 py-1.5 bg-[hsl(var(--secondary))] border border-[hsl(var(--border))] rounded text-xs font-medium hover:bg-[hsl(var(--accent))] transition-colors disabled:opacity-50"
          >
            {isChecking ? (
              <>
                <Loader2 size={14} className="animate-spin" /> Checking...
              </>
            ) : (
              <>
                <Shield size={14} /> Check Compatibility
              </>
            )}
          </button>
        ) : canDownload ? (
          <button
            onClick={onDownload}
            disabled={isDownloading}
            className="flex items-center gap-1 px-3 py-1.5 bg-[hsl(var(--primary))] text-white rounded text-xs font-medium disabled:opacity-50 hover:opacity-90 transition-opacity"
          >
            {isDownloading ? (
              <>
                <Loader2 size={14} className="animate-spin" /> {progress}%
              </>
            ) : (
              <>
                <Download size={14} /> Download
              </>
            )}
          </button>
        ) : canConvert ? (
          <button
            onClick={onConvert}
            disabled={!!isConverting}
            className="flex items-center gap-1 px-3 py-1.5 bg-orange-600 text-white rounded text-xs font-medium disabled:opacity-50 hover:opacity-90 transition-opacity"
          >
            {isConverting ? (
              <>
                <Loader2 size={14} className="animate-spin" />{" "}
                {conversionProgress?.progressPct ?? 0}%
              </>
            ) : (
              <>
                <RefreshCw size={14} /> Convert & Download
              </>
            )}
          </button>
        ) : null}
      </div>
    </div>
  );
}

function HuggingFaceSection({
  installedIds,
  onRefreshModels,
}: {
  installedIds: Set<string>;
  onRefreshModels: () => void;
}) {
  const {
    models,
    loading,
    error,
    actionError,
    clearActionError,
    hasMore,
    search,
    loadMore,
    compatibilityCache,
    checkingCompatibility,
    checkCompatibility,
    downloads,
    downloadHf,
    convertHf,
    conversionProgress,
    removeHf,
  } = useHuggingFaceModels();
  const [inputValue, setInputValue] = useState("");
  const debounceRef = useRef<ReturnType<typeof setTimeout>>(undefined);

  const handleSearchChange = useCallback(
    (e: React.ChangeEvent<HTMLInputElement>) => {
      const value = e.target.value;
      setInputValue(value);
      clearTimeout(debounceRef.current);
      debounceRef.current = setTimeout(() => search(value), 400);
    },
    [search]
  );

  useEffect(() => {
    return () => clearTimeout(debounceRef.current);
  }, []);

  return (
    <section>
      <h3 className="text-sm font-semibold text-[hsl(var(--muted-foreground))] mb-3 uppercase tracking-wider">
        Browse HuggingFace TTS Models
      </h3>

      <div className="relative mb-4">
        <Search
          size={16}
          className="absolute left-3 top-1/2 -translate-y-1/2 text-[hsl(var(--muted-foreground))]"
        />
        <input
          type="text"
          value={inputValue}
          onChange={handleSearchChange}
          placeholder="Search models..."
          className="w-full pl-9 pr-3 py-2 bg-[hsl(var(--secondary))] border border-[hsl(var(--border))] rounded-md text-sm placeholder:text-[hsl(var(--muted-foreground))] focus:outline-none focus:ring-1 focus:ring-[hsl(var(--primary))]"
        />
      </div>

      {error && (
        <p className="text-sm text-[hsl(var(--destructive))] mb-3">{error}</p>
      )}

      {actionError && (
        <div className="flex items-start gap-2 p-3 bg-[hsl(var(--destructive))]/10 border border-[hsl(var(--destructive))]/30 rounded-md mb-3">
          <p className="text-sm text-[hsl(var(--destructive))] flex-1">
            {actionError}
          </p>
          <button
            onClick={clearActionError}
            className="text-[hsl(var(--destructive))] hover:opacity-70 text-xs font-medium shrink-0"
          >
            Dismiss
          </button>
        </div>
      )}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {models.map((model) => {
          const sanitizedId = model.repoId.replace("/", "--");
          const isInstalled = installedIds.has(sanitizedId);
          return (
            <HfModelCard
              key={model.repoId}
              model={model}
              compatibility={compatibilityCache.get(model.repoId)}
              isChecking={checkingCompatibility.has(model.repoId)}
              isInstalled={isInstalled}
              downloadProgress={downloads.get(sanitizedId)}
              conversionProgress={conversionProgress.get(sanitizedId)}
              onCheckCompatibility={() => checkCompatibility(model.repoId)}
              onDownload={() => downloadHf(model.repoId, onRefreshModels)}
              onConvert={() => convertHf(model.repoId, onRefreshModels)}
              onRemove={() => removeHf(model.repoId, onRefreshModels)}
            />
          );
        })}
      </div>

      {loading && (
        <div className="flex justify-center py-4">
          <Loader2
            className="animate-spin text-[hsl(var(--muted-foreground))]"
            size={24}
          />
        </div>
      )}

      {!loading && hasMore && models.length > 0 && (
        <div className="flex justify-center mt-4">
          <button
            onClick={loadMore}
            className="px-4 py-2 bg-[hsl(var(--secondary))] border border-[hsl(var(--border))] rounded-md text-sm hover:bg-[hsl(var(--accent))] transition-colors"
          >
            Load More
          </button>
        </div>
      )}

      {!loading && models.length === 0 && !error && (
        <p className="text-sm text-[hsl(var(--muted-foreground))]">
          No models found.
        </p>
      )}
    </section>
  );
}

export default function ModelHubPage() {
  const { available, installed, loading, downloads, download, remove, refresh } =
    useModels();
  const installedIds = new Set(installed.map((m) => m.id));

  if (loading) {
    return (
      <div className="flex items-center justify-center h-64">
        <Loader2
          className="animate-spin text-[hsl(var(--muted-foreground))]"
          size={32}
        />
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <h2 className="text-2xl font-bold">Model Hub</h2>

      {installed.length > 0 && (
        <section>
          <h3 className="text-sm font-semibold text-[hsl(var(--muted-foreground))] mb-3 uppercase tracking-wider">
            Installed
          </h3>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
            {installed.map((model) => (
              <ModelCard
                key={model.id}
                model={model}
                isInstalled={true}
                onDownload={() => {}}
                onDelete={() => remove(model.id)}
              />
            ))}
          </div>
        </section>
      )}

      <section>
        <h3 className="text-sm font-semibold text-[hsl(var(--muted-foreground))] mb-3 uppercase tracking-wider">
          Available
        </h3>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {available
            .filter((m) => !installedIds.has(m.id))
            .map((model) => (
              <ModelCard
                key={model.id}
                model={model}
                isInstalled={false}
                downloadProgress={downloads.get(model.id)}
                onDownload={() => download(model.id)}
                onDelete={() => {}}
              />
            ))}
        </div>
        {available.filter((m) => !installedIds.has(m.id)).length === 0 &&
          !loading && (
            <p className="text-sm text-[hsl(var(--muted-foreground))]">
              All models are installed.
            </p>
          )}
      </section>

      <HuggingFaceSection
        installedIds={installedIds}
        onRefreshModels={refresh}
      />
    </div>
  );
}
