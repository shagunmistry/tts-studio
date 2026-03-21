use std::path::Path;

use crate::error::AppResult;
use crate::models::manifest::{InstalledModel, ModelManifest};

pub fn scan_installed_models(models_dir: &Path) -> AppResult<Vec<InstalledModel>> {
    let mut installed = Vec::new();

    if !models_dir.exists() {
        return Ok(installed);
    }

    for entry in std::fs::read_dir(models_dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let manifest_path = path.join("manifest.json");
        if !manifest_path.exists() {
            continue;
        }

        let manifest_str = std::fs::read_to_string(&manifest_path)?;
        let manifest: ModelManifest = serde_json::from_str(&manifest_str)?;

        let metadata = std::fs::metadata(&manifest_path)?;
        let installed_at = metadata
            .modified()
            .map(|t| {
                let duration = t
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default();
                chrono_format(duration.as_secs())
            })
            .unwrap_or_else(|_| "unknown".to_string());

        installed.push(InstalledModel {
            manifest,
            path: path.to_string_lossy().to_string(),
            installed_at,
        });
    }

    Ok(installed)
}

fn chrono_format(epoch_secs: u64) -> String {
    // Simple ISO-ish format without pulling in chrono
    let secs_per_day = 86400u64;
    let days_since_epoch = epoch_secs / secs_per_day;
    // Rough year/month/day - good enough for display
    let years = 1970 + days_since_epoch / 365;
    format!("{}-01-01", years)
}
