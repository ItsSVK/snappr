pub mod window;
pub mod selection_view;

use anyhow::Result;
use crate::screenshot;

/// Show the selection overlay for area screenshot
pub unsafe fn show_selection_overlay() -> Result<()> {
    // Resolve the target display once so the pre-capture and the overlay window are
    // guaranteed to use the same screen - fixes area selection being wrong/broken when
    // the cursor is on a secondary display.
    let display = screenshot::get_display_with_cursor();

    // IMPORTANT: Capture the screen BEFORE showing the overlay
    // This ensures the overlay won't appear in the screenshot
    if let Err(e) = screenshot::pre_capture_screen(&display) {
        eprintln!("Failed to pre-capture screen: {}", e);
        return Err(e);
    }

    // Now show the overlay for selection, on the same display that was captured
    window::create_and_show_overlay(&display)
}
