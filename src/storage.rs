use anyhow::{Result, Context};
use chrono::Local;
use std::fs;
use std::path::PathBuf;

/// Get the screenshots directory path
pub fn get_screenshots_dir() -> Result<PathBuf> {
    let home = dirs::home_dir()
        .context("Failed to get home directory")?;
    
    let screenshots_dir = home.join("Documents").join("Screenshots").join("Snappr");
    
    // Create directory if it doesn't exist
    fs::create_dir_all(&screenshots_dir)
        .context("Failed to create screenshots directory")?;
    
    Ok(screenshots_dir)
}

/// Generate a timestamped filename for a screenshot
pub fn generate_filename() -> String {
    let timestamp = Local::now().format("%Y%m%d-%H%M%S");
    format!("Screenshot-{}.png", timestamp)
}

/// Save PNG data to the screenshots directory
pub fn save_screenshot(png_data: &[u8]) -> Result<PathBuf> {
    let dir = get_screenshots_dir()?;
    let filename = generate_filename();
    let filepath = dir.join(&filename);
    
    fs::write(&filepath, png_data)
        .context("Failed to write screenshot file")?;
    
    Ok(filepath)
}
