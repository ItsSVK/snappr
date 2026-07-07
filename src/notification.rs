use cocoa::base::{id, nil};
use cocoa::foundation::{NSString, NSURL};
use objc::{msg_send, sel, sel_impl, class};
use objc::runtime::Class;
use std::sync::Once;
use std::path::Path;

#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    fn AudioServicesPlaySystemSound(sound_id: u32);
    fn AudioServicesCreateSystemSoundID(
        in_file_url: *const std::ffi::c_void,
        out_sound_id: *mut u32,
    ) -> i32;
    fn AudioServicesDisposeSystemSoundID(sound_id: u32);
}

// Cache the camera shutter sound ID
static mut SHUTTER_SOUND_ID: u32 = 0;
static INIT_SOUND: Once = Once::new();

/// Initialize and cache the camera shutter sound
unsafe fn init_shutter_sound() {
    INIT_SOUND.call_once(|| {
        // Try to load ScreenCapture.aif from app bundle resources
        let bundle: id = msg_send![class!(NSBundle), mainBundle];
        let sound_name = NSString::alloc(nil).init_str("ScreenCapture");
        let sound_type = NSString::alloc(nil).init_str("aif");
        let mut sound_path: id = msg_send![bundle, pathForResource:sound_name ofType:sound_type];
        
        // If not found in bundle (running directly with cargo run), try project directory
        if sound_path.is_null() {
            let possible_paths = [
                "resources/ScreenCapture.aif",
                "ScreenCapture.aif",
                "../resources/ScreenCapture.aif",
                "../../resources/ScreenCapture.aif",
            ];
            
            for path_str in possible_paths.iter() {
                if Path::new(path_str).exists() {
                    sound_path = NSString::alloc(nil).init_str(path_str);
                    break;
                }
            }
        }
        
        if !sound_path.is_null() {
            // Create NSURL from path
            let url: id = msg_send![class!(NSURL), fileURLWithPath: sound_path];
            
            if !url.is_null() {
                // Convert NSURL to CFURLRef (they're toll-free bridged)
                let cf_url = url as *const std::ffi::c_void;
                
                // Create system sound ID from the file
                let mut sound_id: u32 = 0;
                let result = AudioServicesCreateSystemSoundID(cf_url, &mut sound_id);
                
                if result == 0 && sound_id != 0 {
                    SHUTTER_SOUND_ID = sound_id;
                    return;
                }
            }
        }
        
        // If all paths fail, use a system sound ID that sounds good
        // 0x00000FFE = kSystemSoundID_FlashScreen (a nice click sound)
        SHUTTER_SOUND_ID = 0x00000FFE;
    });
}

/// Play camera shutter sound for screenshot feedback
unsafe fn play_system_sound() {
    init_shutter_sound();
    AudioServicesPlaySystemSound(SHUTTER_SOUND_ID);
}

/// Show a notification when a screenshot is taken
pub unsafe fn notify_screenshot_taken() {
    // Play system sound for immediate feedback (this always works)
    play_system_sound();
    
    // Try to show a notification using NSUserNotificationCenter
    // Note: On macOS 10.14+, notifications may only show if app is in dock or has proper entitlements
    if let Some(center_class) = Class::get("NSUserNotificationCenter") {
        let center: id = msg_send![center_class, defaultUserNotificationCenter];
        
        if let Some(notification_class) = Class::get("NSUserNotification") {
            let notification: id = msg_send![notification_class, alloc];
            let notification: id = msg_send![notification, init];
            
            // Set notification title
            let title = NSString::alloc(nil).init_str("Screenshot Taken");
            let _: () = msg_send![notification, setTitle: title];
            
            // Set notification message
            let message = NSString::alloc(nil).init_str("Screenshot saved and copied to clipboard");
            let _: () = msg_send![notification, setInformativeText: message];
            
            // Show an action button; clicking the banner or button will trigger delegate
            let _: () = msg_send![notification, setHasActionButton: cocoa::base::YES];
            let _: () = msg_send![notification, setActionButtonTitle: NSString::alloc(nil).init_str("Show")];

            // Don't set sound since we already played one
            let _: () = msg_send![notification, setSoundName: nil];
            
            // Deliver the notification
            let _: () = msg_send![center, deliverNotification: notification];
        }
    }
}

/// Show a native alert dialog with an error message.
///
/// eprintln! output is invisible once Snappr is launched as a packaged .app (no attached
/// terminal), so failures on the capture path need a visible fallback or the user just sees
/// nothing happen.
pub unsafe fn show_error_alert(message: &str) {
    let alert: id = msg_send![class!(NSAlert), alloc];
    let alert: id = msg_send![alert, init];

    let title = NSString::alloc(nil).init_str("Snappr");
    let _: () = msg_send![alert, setMessageText: title];

    let text = NSString::alloc(nil).init_str(message);
    let _: () = msg_send![alert, setInformativeText: text];

    let _: i64 = msg_send![alert, runModal];
}

