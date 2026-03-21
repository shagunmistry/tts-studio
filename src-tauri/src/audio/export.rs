use std::path::Path;

use crate::error::{AppError, AppResult};

pub fn export_wav(samples: &[f32], sample_rate: u32, path: &Path) -> AppResult<()> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut writer = hound::WavWriter::create(path, spec)
        .map_err(|e| AppError::Other(format!("Failed to create WAV file: {}", e)))?;

    for &sample in samples {
        // Convert f32 [-1.0, 1.0] to i16
        let clamped = sample.clamp(-1.0, 1.0);
        let value = (clamped * 32767.0) as i16;
        writer
            .write_sample(value)
            .map_err(|e| AppError::Other(format!("Failed to write sample: {}", e)))?;
    }

    writer
        .finalize()
        .map_err(|e| AppError::Other(format!("Failed to finalize WAV: {}", e)))?;

    Ok(())
}
