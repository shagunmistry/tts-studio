use std::path::PathBuf;

use tauri::State;

use crate::audio::export::export_wav;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[tauri::command]
pub fn play_audio(state: State<'_, AppState>) -> AppResult<()> {
    let audio = state.last_audio.lock().unwrap();
    let audio = audio.as_ref().ok_or(AppError::NoAudio)?;

    let mut player = state.audio_player.lock().unwrap();
    player.start().map_err(AppError::Other)?;
    player.append(&audio.samples, audio.sample_rate);

    Ok(())
}

#[tauri::command]
pub fn stop_audio(state: State<'_, AppState>) -> AppResult<()> {
    state.generation.cancel();
    let mut player = state.audio_player.lock().unwrap();
    player.stop();
    Ok(())
}

#[tauri::command]
pub fn export_audio(state: State<'_, AppState>, path: String) -> AppResult<()> {
    let audio = state.last_audio.lock().unwrap();
    let audio = audio.as_ref().ok_or(AppError::NoAudio)?;

    export_wav(&audio.samples, audio.sample_rate, &PathBuf::from(path))?;

    Ok(())
}
