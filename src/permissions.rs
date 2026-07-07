use cocoa::base::{id, nil};
use cocoa::foundation::NSString;
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;
use std::ffi::{c_void, CString};
use std::os::raw::c_char;

// CGPreflightScreenCaptureAccess / CGRequestScreenCaptureAccess are the real public
// CoreGraphics APIs for this (added in macOS 10.15). They're loaded dynamically via dlsym
// rather than linked directly so Snappr doesn't fail to launch at all on the pre-Catalina
// systems it still claims to support (LSMinimumSystemVersion 10.13) - on those there is no
// screen-recording privacy gate at all, so capture is simply always allowed.
const RTLD_DEFAULT: *mut c_void = -2isize as *mut c_void;

extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

unsafe fn call_bool_fn(symbol: &str) -> Option<bool> {
    let name = CString::new(symbol).ok()?;
    let ptr = dlsym(RTLD_DEFAULT, name.as_ptr());
    if ptr.is_null() {
        return None; // symbol unavailable - macOS older than 10.15
    }
    let func: unsafe extern "C" fn() -> bool = std::mem::transmute(ptr);
    Some(func())
}

/// Check if screen recording permission is granted, using the real TCC preflight API.
///
/// This used to work by attempting an actual screen capture and checking whether it
/// "succeeded" - but CGDisplay::screenshot never fails just because permission is missing;
/// it silently returns a stripped-down image (desktop/wallpaper only, no other apps'
/// window content). That made the old check always report "granted" even when it wasn't,
/// so screenshots quietly missed all other apps' content with no indication anything was
/// wrong.
pub unsafe fn check_screen_recording_permission() -> bool {
    // Pre-10.15 macOS has no screen-recording privacy gate at all.
    call_bool_fn("CGPreflightScreenCaptureAccess").unwrap_or(true)
}

/// Request screen recording permission
pub unsafe fn request_screen_recording_permission() -> Result<()> {
    if !check_screen_recording_permission() {
        // Triggers the system permission dialog, but only if the user has never been
        // asked before. If it was previously denied, this returns false without showing
        // anything, so we also point the user at System Settings directly.
        call_bool_fn("CGRequestScreenCaptureAccess");
        show_permission_alert();
    }
    Ok(())
}

/// Show an alert (and open System Settings) explaining screen recording permission
unsafe fn show_permission_alert() {
    eprintln!("\n===========================================");
    eprintln!("SCREEN RECORDING PERMISSION REQUIRED");
    eprintln!("===========================================");
    eprintln!("Snappr needs Screen Recording permission to capture other apps' windows.");
    eprintln!("");
    eprintln!("Please go to:");
    eprintln!("  System Settings > Privacy & Security > Screen Recording");
    eprintln!("  and enable Snappr, then quit and reopen Snappr.");
    eprintln!("===========================================\n");

    crate::notification::show_error_alert(
        "Snappr needs Screen Recording permission to capture other apps' windows.\n\n\
         System Settings > Privacy & Security > Screen Recording will open - enable \
         Snappr there, then quit and reopen Snappr.",
    );

    open_screen_recording_settings();
}

/// Open System Settings to Screen Recording pane
unsafe fn open_screen_recording_settings() {
    let url_string = NSString::alloc(nil)
        .init_str("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture");

    let url: id = msg_send![class!(NSURL), URLWithString: url_string];
    let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
    let _: () = msg_send![workspace, openURL: url];
}
