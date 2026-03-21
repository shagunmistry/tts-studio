use std::path::Path;

use tauri::ipc::Channel;

use crate::error::{AppError, AppResult};

use super::env_manager::{ensure_provisioned, python_executable, ConversionProgress};

/// Convert a HuggingFace model to ONNX using the bundled Python environment.
/// Handles provisioning automatically on first use.
pub async fn convert_to_onnx(
    model_dir: &Path,
    repo_id: &str,
    channel: &Channel<ConversionProgress>,
    model_id: &str,
) -> AppResult<String> {
    // Ensure Python environment is ready (downloads + installs on first use)
    ensure_provisioned(channel, model_id).await?;

    let python = python_executable();
    let output_dir = model_dir.to_string_lossy().to_string();

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "converting".to_string(),
        progress_pct: 65,
        message: "Starting ONNX conversion...".to_string(),
        error: None,
    });

    // Build the conversion script
    let script = format!(
        r#"
import sys
import os

try:
    from optimum.exporters.onnx import main_export
    print("PROGRESS:70:Using optimum exporter...")
    main_export("{repo_id}", "{output_dir}", task="text-to-audio")
    print("PROGRESS:90:Conversion complete")
    print("SUCCESS:optimum")
except Exception as e1:
    print(f"OPTIMUM_FAILED:{{e1}}", file=sys.stderr)
    # Fallback: try with transformers + torch directly
    try:
        import torch
        from transformers import AutoModel, AutoConfig
        print("PROGRESS:70:Using torch.onnx.export fallback...")

        config = AutoConfig.from_pretrained("{repo_id}")
        model = AutoModel.from_pretrained("{repo_id}")
        model.eval()

        # Try basic export with dummy input
        dummy_input = torch.randint(0, 100, (1, 10))
        output_path = os.path.join("{output_dir}", "model.onnx")

        torch.onnx.export(
            model,
            (dummy_input,),
            output_path,
            opset_version=14,
            input_names=["input_ids"],
            output_names=["output"],
            dynamic_axes={{"input_ids": {{0: "batch", 1: "sequence"}}, "output": {{0: "batch"}}}}
        )
        print("PROGRESS:90:Conversion complete")
        print("SUCCESS:torch")
    except Exception as e2:
        print(f"TORCH_FAILED:{{e2}}", file=sys.stderr)
        print("FAILED")
        sys.exit(1)
"#,
        repo_id = repo_id,
        output_dir = output_dir.replace('\\', "\\\\").replace('"', "\\\""),
    );

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "converting".to_string(),
        progress_pct: 68,
        message: "Running Python conversion (this may take several minutes)...".to_string(),
        error: None,
    });

    let output = tokio::process::Command::new(&python)
        .args(["-c", &script])
        .output()
        .await
        .map_err(|e| AppError::Other(format!("Failed to run Python: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse progress from stdout
    for line in stdout.lines() {
        if line.starts_with("PROGRESS:") {
            let parts: Vec<&str> = line.splitn(3, ':').collect();
            if parts.len() >= 3 {
                if let Ok(pct) = parts[1].parse::<u8>() {
                    let _ = channel.send(ConversionProgress {
                        model_id: model_id.to_string(),
                        stage: "converting".to_string(),
                        progress_pct: pct,
                        message: parts[2].to_string(),
                        error: None,
                    });
                }
            }
        }
    }

    if !output.status.success() || stdout.contains("FAILED") {
        let _ = channel.send(ConversionProgress {
            model_id: model_id.to_string(),
            stage: "failed".to_string(),
            progress_pct: 0,
            message: "Conversion failed".to_string(),
            error: Some(stderr.to_string()),
        });
        return Err(AppError::Other(format!(
            "ONNX conversion failed: {}",
            stderr
        )));
    }

    // Determine engine type from generated files
    let engine = detect_converted_engine(model_dir);

    let _ = channel.send(ConversionProgress {
        model_id: model_id.to_string(),
        stage: "completed".to_string(),
        progress_pct: 100,
        message: format!("Conversion complete (engine: {})", engine),
        error: None,
    });

    Ok(engine)
}

/// Look at generated ONNX files to determine what engine to use
fn detect_converted_engine(model_dir: &Path) -> String {
    let has_onnx = std::fs::read_dir(model_dir)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .any(|e| {
                    e.path()
                        .extension()
                        .is_some_and(|ext| ext == "onnx")
                })
        })
        .unwrap_or(false);

    if !has_onnx {
        return "incompatible".to_string();
    }

    // Check if config.json has clues about the architecture
    let config_path = model_dir.join("config.json");
    if config_path.exists() {
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(model_type) = config.get("model_type").and_then(|v| v.as_str()) {
                    if model_type == "vits" {
                        return "vits".to_string();
                    }
                }
                // Check for VITS-like config keys
                if config.get("characters").is_some() || config.get("audio").is_some() {
                    return "vits".to_string();
                }
            }
        }
    }

    "onnx_generic".to_string()
}
