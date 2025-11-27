pub mod window;
pub mod selection_view;

use anyhow::Result;
use crate::screenshot;

/// Show the selection overlay for area screenshot
pub unsafe fn show_selection_overlay() -> Result<()> {
    // IMPORTANT: Capture the screen BEFORE showing the overlay
    // This ensures the overlay won't appear in the screenshot
    if let Err(e) = screenshot::pre_capture_screen() {
        eprintln!("Failed to pre-capture screen: {}", e);
        return Err(e);
    }
    
    // Now show the overlay for selection
    window::create_and_show_overlay()
}
