pub mod exec;
pub mod mentor;
pub mod new;
pub mod review;
pub mod sync;

use std::path::Path;

use crate::error::AppError;

/// Write a generated note (mentor brief, review prose), creating its directory first.
pub fn write_note(path: &Path, body: &str) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| AppError::io(format!("cannot create {}", parent.display()), e))?;
    }
    std::fs::write(path, body).map_err(|e| AppError::io(format!("cannot write {}", path.display()), e))
}
