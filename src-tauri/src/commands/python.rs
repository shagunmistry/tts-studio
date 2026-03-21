use crate::error::AppResult;
use crate::python::env_manager::{check_status, PythonEnvStatus};

#[tauri::command]
pub fn check_python_environment() -> AppResult<PythonEnvStatus> {
    Ok(check_status())
}
