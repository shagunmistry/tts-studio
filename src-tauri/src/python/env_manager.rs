use std::path::PathBuf;

use futures_util::StreamExt;
use serde::Serialize;
use tauri::ipc::Channel;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionProgress {
    pub model_id: String,
    pub stage: String,
    pub progress_pct: u8,
    pub message: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonEnvStatus {
    pub provisioned: bool,
    pub python_path: String,
    pub env_size_bytes: u64,
}

/// Root directory for the app's data
fn app_data_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".tts-studio")
}

/// Directory where the standalone Python environment lives
pub fn python_env_dir() -> PathBuf {
    app_data_dir().join("python-env")
}

/// Marker file indicating provisioning completed successfully
fn setup_complete_marker() -> PathBuf {
    python_env_dir().join("setup-complete")
}

/// Check if the Python environment has been provisioned
pub fn is_provisioned() -> bool {
    setup_complete_marker().exists()
}

/// Path to the Python executable inside the standalone distribution
pub fn python_executable() -> PathBuf {
    let env = python_env_dir();
    if cfg!(target_os = "windows") {
        env.join("python").join("install").join("python.exe")
    } else {
        env.join("python").join("install").join("bin").join("python3")
    }
}

/// Get the download URL for python-build-standalone for the current platform
fn python_standalone_url() -> AppResult<&'static str> {
    // Using CPython 3.11.11 from python-build-standalone
    let url = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => {
            "https://github.com/indygreg/python-build-standalone/releases/download/20250317/cpython-3.11.12+20250317-aarch64-apple-darwin-install_only.tar.gz"
        }
        ("macos", "x86_64") => {
            "https://github.com/indygreg/python-build-standalone/releases/download/20250317/cpython-3.11.12+20250317-x86_64-apple-darwin-install_only.tar.gz"
        }
        ("linux", "x86_64") => {
            "https://github.com/indygreg/python-build-standalone/releases/download/20250317/cpython-3.11.12+20250317-x86_64-unknown-linux-gnu-install_only.tar.gz"
        }
        ("linux", "aarch64") => {
            "https://github.com/indygreg/python-build-standalone/releases/download/20250317/cpython-3.11.12+20250317-aarch64-unknown-linux-gnu-install_only.tar.gz"
        }
        ("windows", "x86_64") => {
            "https://github.com/indygreg/python-build-standalone/releases/download/20250317/cpython-3.11.12+20250317-x86_64-pc-windows-msvc-shared-install_only.tar.gz"
        }
        (os, arch) => {
            return Err(AppError::Other(format!(
                "Unsupported platform: {os}-{arch}. Model conversion is not available on this platform."
            )));
        }
    };
    Ok(url)
}

/// Check the current status of the Python environment
pub fn check_status() -> PythonEnvStatus {
    let provisioned = is_provisioned();
    let python_path = if provisioned {
        python_executable().to_string_lossy().to_string()
    } else {
        String::new()
    };

    let env_size_bytes = if provisioned {
        dir_size(&python_env_dir()).unwrap_or(0)
    } else {
        0
    };

    PythonEnvStatus {
        provisioned,
        python_path,
        env_size_bytes,
    }
}

fn dir_size(path: &PathBuf) -> std::io::Result<u64> {
    let mut total = 0;
    if path.is_dir() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let meta = entry.metadata()?;
            if meta.is_dir() {
                total += dir_size(&entry.path())?;
            } else {
                total += meta.len();
            }
        }
    }
    Ok(total)
}

/// Provision the Python environment if not already done.
/// Downloads python-build-standalone and installs required packages.
pub async fn ensure_provisioned(
    channel: &Channel<ConversionProgress>,
    model_id: &str,
) -> AppResult<()> {
    if is_provisioned() {
        return Ok(());
    }

    let env_dir = python_env_dir();

    // Clean up any partial previous attempt
    if env_dir.exists() {
        let _ = std::fs::remove_dir_all(&env_dir);
    }
    std::fs::create_dir_all(&env_dir)?;

    let url = python_standalone_url()?;

    // Step 1: Download Python standalone
    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 5,
        message: "Downloading Python runtime (one-time setup, ~25MB)...".to_string(),
        error: None,
    });

    let tarball_path = env_dir.join("python-standalone.tar.gz");
    download_file(url, &tarball_path, channel, model_id).await?;

    // Step 2: Extract
    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 30,
        message: "Extracting Python runtime...".to_string(),
        error: None,
    });

    extract_tarball(&tarball_path, &env_dir)?;
    let _ = std::fs::remove_file(&tarball_path);

    // Verify python executable exists
    let python = python_executable();
    if !python.exists() {
        let _ = std::fs::remove_dir_all(&env_dir);
        return Err(AppError::Other(
            "Failed to extract Python runtime: executable not found".to_string(),
        ));
    }

    // Step 3: Install pip packages
    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 40,
        message: "Installing conversion tools (optimum + torch, ~900MB)...".to_string(),
        error: None,
    });

    install_packages(&python, channel, model_id).await?;

    // Mark as complete
    std::fs::write(setup_complete_marker(), "ok")?;

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 60,
        message: "Python environment ready".to_string(),
        error: None,
    });

    Ok(())
}

async fn download_file(
    url: &str,
    dest: &PathBuf,
    channel: &Channel<ConversionProgress>,
    model_id: &str,
) -> AppResult<()> {
    let client = reqwest::Client::new();
    let response = client
        .get(url)
        .header("User-Agent", "TTS-Studio/0.1")
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(AppError::Other(format!(
            "Failed to download Python runtime: HTTP {}",
            response.status()
        )));
    }

    let total = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut stream = response.bytes_stream();
    let mut file = std::fs::File::create(dest)?;

    use std::io::Write;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(AppError::Download)?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        if total > 0 {
            let pct = ((downloaded as f64 / total as f64) * 25.0) as u8 + 5; // 5-30%
            let _ = channel.send(ConversionProgress {
                model_id: model_id.to_string(),
                stage: "provisioning".to_string(),
                progress_pct: pct.min(30),
                message: format!(
                    "Downloading Python runtime ({:.0} MB / {:.0} MB)...",
                    downloaded as f64 / 1_000_000.0,
                    total as f64 / 1_000_000.0
                ),
                error: None,
            });
        }
    }

    Ok(())
}

fn extract_tarball(tarball: &PathBuf, dest: &PathBuf) -> AppResult<()> {
    let file = std::fs::File::open(tarball)?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    archive.unpack(dest)?;
    Ok(())
}

async fn install_packages(
    python: &PathBuf,
    channel: &Channel<ConversionProgress>,
    model_id: &str,
) -> AppResult<()> {
    // First upgrade pip
    let pip_output = tokio::process::Command::new(python)
        .args(["-m", "pip", "install", "--upgrade", "pip"])
        .output()
        .await
        .map_err(|e| AppError::Other(format!("Failed to run pip upgrade: {}", e)))?;

    if !pip_output.status.success() {
        let stderr = String::from_utf8_lossy(&pip_output.stderr);
        return Err(AppError::Other(format!("pip upgrade failed: {}", stderr)));
    }

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 45,
        message: "Installing torch (CPU)...".to_string(),
        error: None,
    });

    // Install torch CPU-only (smaller download)
    let torch_output = tokio::process::Command::new(python)
        .args([
            "-m", "pip", "install",
            "torch", "torchaudio",
            "--index-url", "https://download.pytorch.org/whl/cpu",
        ])
        .output()
        .await
        .map_err(|e| AppError::Other(format!("Failed to install torch: {}", e)))?;

    if !torch_output.status.success() {
        let stderr = String::from_utf8_lossy(&torch_output.stderr);
        return Err(AppError::Other(format!("torch installation failed: {}", stderr)));
    }

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "provisioning".to_string(),
        progress_pct: 55,
        message: "Installing optimum exporters...".to_string(),
        error: None,
    });

    // Install optimum with ONNX export support
    let optimum_output = tokio::process::Command::new(python)
        .args(["-m", "pip", "install", "optimum[exporters]"])
        .output()
        .await
        .map_err(|e| AppError::Other(format!("Failed to install optimum: {}", e)))?;

    if !optimum_output.status.success() {
        let stderr = String::from_utf8_lossy(&optimum_output.stderr);
        return Err(AppError::Other(format!(
            "optimum installation failed: {}",
            stderr
        )));
    }

    Ok(())
}
