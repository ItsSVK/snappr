use cocoa::appkit::{NSApp, NSMenu, NSMenuItem, NSStatusBar, NSVariableStatusItemLength};
use cocoa::base::{id, nil};
use cocoa::foundation::NSString;
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{msg_send, sel, sel_impl, class};
use std::sync::Once;

use crate::hotkeys;
use crate::permissions;

/// Create and configure the app delegate
pub unsafe fn create_app_delegate() -> id {
    let delegate_class = get_app_delegate_class();
    let delegate: id = msg_send![delegate_class, new];
    delegate
}

/// Get or create the AppDelegate class
unsafe fn get_app_delegate_class() -> &'static Class {
    static INIT: Once = Once::new();
    static mut CLASS: Option<&'static Class> = None;
    
    INIT.call_once(|| {
        let superclass = class!(NSObject);
        let mut decl = ClassDecl::new("SnapprAppDelegate", superclass).unwrap();
        
        // Add applicationDidFinishLaunching method
        decl.add_method(
            sel!(applicationDidFinishLaunching:),
            app_did_finish_launching as extern "C" fn(&mut Object, Sel, id),
        );
        
        // Add quit method
        decl.add_method(
            sel!(quit:),
            quit_app as extern "C" fn(&mut Object, Sel, id),
        );
        
        // Add ivar for status item
        decl.add_ivar::<id>("statusItem");
        
        CLASS = Some(decl.register());
    });
    
    CLASS.unwrap()
}

/// Application finished launching - setup everything
extern "C" fn app_did_finish_launching(this: &mut Object, _sel: Sel, _notification: id) {
    unsafe {
        // Check screen recording permission (don't request on every launch)
        // Only show alert if permission is definitely not granted
        if !permissions::check_screen_recording_permission() {
            // Only show alert once, don't keep requesting
            static mut PERMISSION_ALERT_SHOWN: bool = false;
            if !PERMISSION_ALERT_SHOWN {
                let _ = permissions::request_screen_recording_permission();
                PERMISSION_ALERT_SHOWN = true;
            }
        }
        
        // Register global hotkeys
        if let Err(e) = hotkeys::register_hotkeys() {
            eprintln!("Failed to register hotkeys: {}", e);
        }
        
        // Create menu bar item
        create_menu_bar_item(this);
    }
}

/// Create the menu bar status item
unsafe fn create_menu_bar_item(delegate: &mut Object) {
    let status_bar = NSStatusBar::systemStatusBar(nil);
    let status_item = status_bar.statusItemWithLength_(NSVariableStatusItemLength);
    
    // Retain the status item so it doesn't get deallocated
    let _: id = msg_send![status_item, retain];
    
    // Set the icon/title - using text instead of emoji for better compatibility
    let title = NSString::alloc(nil);
    let title = NSString::init_str(title, "Snappr");
    let button: id = msg_send![status_item, button];
    let _: () = msg_send![button, setTitle: title];
    
    // Create menu
    let menu = NSMenu::new(nil);
    
    // Add "About" item
    let about_title = NSString::alloc(nil);
    let about_title = NSString::init_str(about_title, "Snappr v0.1.0");
    let about_item = NSMenuItem::new(nil);
    let _: () = msg_send![about_item, setTitle: about_title];
    menu.addItem_(about_item);
    
    // Add separator
    let separator = NSMenuItem::separatorItem(nil);
    menu.addItem_(separator);
    
    // Add "Quit" item
    let quit_title = NSString::alloc(nil);
    let quit_title = NSString::init_str(quit_title, "Quit Snappr");
    let quit_item = NSMenuItem::alloc(nil);
    let quit_item: id = msg_send![quit_item,
        initWithTitle:quit_title
        action:sel!(quit:)
        keyEquivalent:NSString::alloc(nil).init_str("q")
    ];
    let delegate_id = delegate as *mut Object as id;
    let _: () = msg_send![quit_item, setTarget: delegate_id];
    menu.addItem_(quit_item);
    
    // Set the menu
    let _: () = msg_send![status_item, setMenu: menu];
    
    // Store status item in delegate (retain it so it doesn't get deallocated)
    (*delegate).set_ivar("statusItem", status_item);
}

/// Quit the application
extern "C" fn quit_app(_this: &mut Object, _sel: Sel, _sender: id) {
    unsafe {
        let app = NSApp();
        let _: () = msg_send![app, terminate: nil];
    }
}
