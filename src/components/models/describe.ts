import type { ModelManifest } from "../../types/model";

export const describe = (m: ModelManifest) =>
  [
    m.engine,
    m.size_mb ? `${m.size_mb} MB` : null,
    `${m.voices.length} voice${m.voices.length === 1 ? "" : "s"}`,
    `${m.sample_rate / 1000} kHz`,
    m.description,
  ]
    .filter(Boolean)
    .join(" · ");

export const matches = (m: ModelManifest, query: string) =>
  `${m.name} ${m.description} ${m.engine}`.toLowerCase().includes(query.trim().toLowerCase());
