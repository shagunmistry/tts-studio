use serde_json::Value;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// Forwards voice management requests (list, add, record, delete) to the worker.
#[tauri::command(async)]
pub fn voice_request(state: State<'_, AppState>, request: Value) -> AppResult<Value> {
    let allowed = ["list", "add", "delete", "record_start", "record_stop"];
    if !allowed.contains(&request["cmd"].as_str().unwrap_or_default()) {
        return Err(AppError::Other("Unsupported voice request".to_string()));
    }
    state.voice_worker.lock().unwrap().request(&request)
}
