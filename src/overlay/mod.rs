pub mod window;
pub mod selection_view;

// Re-export close function for external use (e.g., ESC key to cancel)
pub use window::close_active_overlay;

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
