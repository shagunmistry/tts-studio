use std::path::Path;

use futures_util::StreamExt;
use serde::Serialize;
use tauri::ipc::Channel;

use crate::error::{AppError, AppResult};
use crate::models::manifest::ModelManifest;

#[derive(Clone, Serialize)]
pub struct DownloadProgress {
    pub model_id: String,
    pub file_name: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub status: String,
    pub error: Option<String>,
}

pub async fn download_model_files(
    manifest: &ModelManifest,
    dest_dir: &Path,
    channel: Channel<DownloadProgress>,
) -> AppResult<()> {
    std::fs::create_dir_all(dest_dir)?;

    let client = reqwest::Client::new();

    for file in &manifest.files {
        let file_path = dest_dir.join(&file.name);

        let response = client
            .get(&file.url)
            .header("User-Agent", "TTS-Studio/0.1")
            .send()
            .await?;

        if !response.status().is_success() {
            let err = format!("HTTP {} for {}", response.status(), file.url);
            let _ = channel.send(DownloadProgress {
                model_id: manifest.id.clone(),
                file_name: file.name.clone(),
                downloaded_bytes: 0,
                total_bytes: file.size_bytes,
                status: "failed".to_string(),
                error: Some(err.clone()),
            });
            return Err(AppError::Other(err));
        }

        let total = response.content_length().unwrap_or(file.size_bytes);
        let mut downloaded: u64 = 0;
        let mut stream = response.bytes_stream();
        if let Some(parent) = file_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out_file = std::fs::File::create(&file_path)?;

        use std::io::Write;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(AppError::Download)?;
            out_file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;

            let _ = channel.send(DownloadProgress {
                model_id: manifest.id.clone(),
                file_name: file.name.clone(),
                downloaded_bytes: downloaded,
                total_bytes: total,
                status: "downloading".to_string(),
                error: None,
            });
        }
    }

    // Write manifest
    let manifest_json = serde_json::to_string_pretty(manifest)?;
    std::fs::write(dest_dir.join("manifest.json"), manifest_json)?;

    let _ = channel.send(DownloadProgress {
        model_id: manifest.id.clone(),
        file_name: "".to_string(),
        downloaded_bytes: 0,
        total_bytes: 0,
        status: "completed".to_string(),
        error: None,
    });

    Ok(())
}
