use core_graphics::display::CGDisplay;
use cocoa::base::{id, nil};
use cocoa::foundation::NSString;
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;

/// Check if screen recording permission is granted
pub unsafe fn check_screen_recording_permission() -> bool {
    // Use CGPreflightScreenCaptureAccess (available on macOS 10.15+)
    // This is the proper way to check permission without triggering prompts
    extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
    }
    
    // Check using the public API
    let has_permission = CGPreflightScreenCaptureAccess();
    if has_permission {
        return true;
    }
    
    // Fallback: try to capture a small area to test permission
    // This will return false if permission is not granted
    CGDisplay::screenshot_permission_check()
}

/// Request screen recording permission
pub unsafe fn request_screen_recording_permission() -> Result<()> {
    if !check_screen_recording_permission() {
        show_permission_alert();
        
        // Attempt to trigger permission dialog by trying to capture
        // This will prompt the user if permission hasn't been granted
        let bounds = CGDisplay::main().bounds();
        let _ = CGDisplay::screenshot(
            bounds,
            core_graphics::display::kCGWindowListOptionOnScreenOnly,
            core_graphics::display::kCGWindowImageDefault,
            CGDisplay::main().id,
        );
    }
    Ok(())
}

/// Show an alert dialog explaining screen recording permission
unsafe fn show_permission_alert() {
    // Print to console since NSAlert is not available in the cocoa crate
    // In a production app, you'd want to use a proper alert dialog
    eprintln!("\n===========================================");
    eprintln!("SCREEN RECORDING PERMISSION REQUIRED");
    eprintln!("===========================================");
    eprintln!("Snappr needs Screen Recording permission to capture screenshots.");
    eprintln!("");
    eprintln!("Please go to:");
    eprintln!("  System Settings > Privacy & Security > Screen Recording");
    eprintln!("  and enable Snappr");
    eprintln!("===========================================\n");
    
    // Automatically open System Settings
    open_screen_recording_settings();
}

/// Open System Settings to Screen Recording pane
unsafe fn open_screen_recording_settings() {
    let url_string = NSString::alloc(nil);
    let url_string = NSString::init_str(url_string, 
        "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture");
    
    let url: id = msg_send![class!(NSURL), URLWithString: url_string];
    let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
    let _: () = msg_send![workspace, openURL: url];
}

// Extension trait for CGDisplay to add permission checking
trait ScreenshotPermission {
    fn screenshot_permission_check() -> bool;
}

impl ScreenshotPermission for CGDisplay {
    fn screenshot_permission_check() -> bool {
        // Try to create a screenshot - if it succeeds, we have permission
        let bounds = CGDisplay::main().bounds();
        match CGDisplay::screenshot(
            bounds,
            core_graphics::display::kCGWindowListOptionOnScreenOnly,
            core_graphics::display::kCGWindowImageDefault,
            CGDisplay::main().id,
        ) {
            Some(_) => true,
            None => false,
        }
    }
}
