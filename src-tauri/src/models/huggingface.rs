use serde::{Deserialize, Serialize};

use crate::error::AppResult;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HfApiModel {
    #[serde(rename = "_id")]
    #[allow(dead_code)]
    pub id: Option<String>,
    #[serde(rename = "modelId")]
    pub model_id: String,
    pub author: Option<String>,
    pub downloads: Option<u64>,
    pub likes: Option<u64>,
    pub library_name: Option<String>,
    pub tags: Option<Vec<String>>,
    #[allow(dead_code)]
    pub pipeline_tag: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceModel {
    pub repo_id: String,
    pub author: String,
    pub downloads: u64,
    pub likes: u64,
    pub library_name: String,
    pub tags: Vec<String>,
    pub url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceSearchResult {
    pub models: Vec<HuggingFaceModel>,
    pub total_fetched: usize,
}

impl From<HfApiModel> for HuggingFaceModel {
    fn from(m: HfApiModel) -> Self {
        let repo_id = m.model_id.clone();
        HuggingFaceModel {
            url: format!("https://huggingface.co/{}", repo_id),
            author: m.author.unwrap_or_default(),
            downloads: m.downloads.unwrap_or(0),
            likes: m.likes.unwrap_or(0),
            library_name: m.library_name.unwrap_or_default(),
            tags: m.tags.unwrap_or_default(),
            repo_id,
        }
    }
}

// --- Repo file tree & compatibility ---

#[derive(Debug, Deserialize)]
pub struct HfRepoFile {
    pub path: String,
    pub size: u64,
    #[serde(rename = "type")]
    pub file_type: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HfModelInfo {
    pub repo_id: String,
    pub compatibility: String,
    pub files: Vec<HfDownloadableFile>,
    pub total_size_bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HfDownloadableFile {
    pub path: String,
    pub size: u64,
    pub url: String,
}

pub async fn fetch_repo_files(repo_id: &str) -> AppResult<Vec<HfRepoFile>> {
    let client = reqwest::Client::new();
    let url = format!("https://huggingface.co/api/models/{}/tree/main", repo_id);
    let files: Vec<HfRepoFile> = client
        .get(&url)
        .header("User-Agent", "TTS-Studio/0.1")
        .send()
        .await?
        .json()
        .await?;
    Ok(files)
}

pub async fn fetch_repo_subdir_files(repo_id: &str, subdir: &str) -> AppResult<Vec<HfRepoFile>> {
    let client = reqwest::Client::new();
    let url = format!(
        "https://huggingface.co/api/models/{}/tree/main/{}",
        repo_id, subdir
    );
    let response = client
        .get(&url)
        .header("User-Agent", "TTS-Studio/0.1")
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(vec![]);
    }
    let files: Vec<HfRepoFile> = response.json().await.unwrap_or_default();
    Ok(files)
}

pub fn detect_compatibility(files: &[HfRepoFile]) -> String {
    let has_onnx = files.iter().any(|f| f.path.ends_with(".onnx"));
    let has_onnx_json = files.iter().any(|f| f.path.ends_with(".onnx.json"));
    let has_kokoro = files
        .iter()
        .any(|f| f.path.contains("kokoro") && f.path.ends_with(".onnx"));
    let has_voices_bin = files.iter().any(|f| f.path == "voices.bin");
    let has_tokens_json = files.iter().any(|f| f.path == "tokens.json");
    let has_config_json = files.iter().any(|f| f.path == "config.json");
    let has_safetensors = files.iter().any(|f| f.path.ends_with(".safetensors"));
    let has_pytorch_bin = files.iter().any(|f| {
        f.path == "pytorch_model.bin" || f.path.ends_with("model.bin")
    });

    // Priority: kokoro -> piper -> onnx_unknown -> convertible -> incompatible
    if has_kokoro || (has_onnx && has_voices_bin && has_tokens_json) {
        return "kokoro".to_string();
    }
    if has_onnx && has_onnx_json {
        return "piper".to_string();
    }
    if has_onnx {
        return "onnx_unknown".to_string();
    }
    // Convertible: has SafeTensors or PyTorch weights + config, but no ONNX
    if (has_safetensors || has_pytorch_bin) && has_config_json {
        return "convertible".to_string();
    }
    "incompatible".to_string()
}

pub fn select_downloadable_files(
    repo_id: &str,
    files: &[HfRepoFile],
    compatibility: &str,
) -> Vec<HfDownloadableFile> {
    let relevant: Vec<&HfRepoFile> = match compatibility {
        "piper" => files
            .iter()
            .filter(|f| {
                f.file_type == "file"
                    && (f.path.ends_with(".onnx")
                        || f.path.ends_with(".onnx.json")
                        || f.path == "config.json")
            })
            .collect(),
        "kokoro" => files
            .iter()
            .filter(|f| {
                f.file_type == "file"
                    && (f.path.ends_with(".onnx")
                        || f.path == "voices.bin"
                        || f.path == "tokens.json"
                        || f.path == "config.json")
            })
            .collect(),
        "convertible" => files
            .iter()
            .filter(|f| {
                f.file_type == "file"
                    && (f.path.ends_with(".safetensors")
                        || f.path == "pytorch_model.bin"
                        || f.path == "config.json"
                        || f.path == "tokenizer.json"
                        || f.path == "tokenizer_config.json"
                        || f.path == "special_tokens_map.json"
                        || f.path == "vocab.json"
                        || f.path == "generation_config.json")
            })
            .collect(),
        _ => files
            .iter()
            .filter(|f| f.file_type == "file" && f.path.ends_with(".onnx"))
            .collect(),
    };

    relevant
        .into_iter()
        .map(|f| HfDownloadableFile {
            url: format!(
                "https://huggingface.co/{}/resolve/main/{}",
                repo_id, f.path
            ),
            path: f.path.clone(),
            size: f.size,
        })
        .collect()
}

pub async fn check_compatibility(repo_id: &str) -> AppResult<HfModelInfo> {
    let mut all_files = fetch_repo_files(repo_id).await?;

    // Check common subdirectories if no ONNX at top level
    let has_onnx_top = all_files.iter().any(|f| f.path.ends_with(".onnx"));
    if !has_onnx_top {
        for subdir in &["onnx", "model"] {
            let sub_files = fetch_repo_subdir_files(repo_id, subdir).await?;
            if !sub_files.is_empty() {
                // Prefix paths with subdir
                for mut f in sub_files {
                    f.path = format!("{}/{}", subdir, f.path);
                    all_files.push(f);
                }
                break;
            }
        }
    }

    let compatibility = detect_compatibility(&all_files);
    let downloadable = select_downloadable_files(repo_id, &all_files, &compatibility);
    let total_size_bytes = downloadable.iter().map(|f| f.size).sum();

    Ok(HfModelInfo {
        repo_id: repo_id.to_string(),
        compatibility,
        files: downloadable,
        total_size_bytes,
    })
}

pub async fn fetch_hf_models(
    query: Option<String>,
    offset: usize,
    limit: usize,
) -> AppResult<HuggingFaceSearchResult> {
    let client = reqwest::Client::new();

    let mut request = client
        .get("https://huggingface.co/api/models")
        .query(&[
            ("pipeline_tag", "text-to-speech"),
            ("sort", "downloads"),
            ("direction", "-1"),
        ])
        .query(&[("offset", &offset.to_string()), ("limit", &limit.to_string())]);

    if let Some(ref q) = query {
        if !q.is_empty() {
            request = request.query(&[("search", q.as_str())]);
        }
    }

    let response: Vec<HfApiModel> = request.send().await?.json().await?;

    let total_fetched = response.len();
    let models = response.into_iter().map(HuggingFaceModel::from).collect();

    Ok(HuggingFaceSearchResult {
        models,
        total_fetched,
    })
}
