mod app_delegate;
mod hotkeys;
mod screenshot;
mod clipboard;
mod storage;
mod permissions;
mod utils;
mod overlay;
mod notification;

use cocoa::appkit::{NSApp, NSApplication, NSApplicationActivationPolicy};
use cocoa::base::nil;
use cocoa::foundation::NSAutoreleasePool;
use objc::{msg_send, sel, sel_impl};

fn main() {
    unsafe {
        // Create autorelease pool
        let _pool = NSAutoreleasePool::new(nil);
        
        // Create the application
        let app = NSApp();
        
        // Set activation policy to Accessory (no dock icon, but can have menu bar)
        app.setActivationPolicy_(NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory);
        
        // Create and set the app delegate
        let delegate = app_delegate::create_app_delegate();
        let _: () = msg_send![app, setDelegate: delegate];
        
        // Activate the application
        let _: () = msg_send![app, activateIgnoringOtherApps: cocoa::base::YES];
        
        // Run the application
        app.run();
    }
}
