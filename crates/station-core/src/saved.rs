use std::path::Path;

use serde::Serialize;

use crate::Result;

/// Writes `content` as JSON beside `file`, then moves it in place: a crash or a full disk leaves the previous file
/// whole.
pub fn save(file: &Path, content: &impl Serialize) -> Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }

    let next = file.with_extension("next");
    std::fs::write(&next, serde_json::to_string_pretty(content)?)?;

    Ok(std::fs::rename(next, file)?)
}
