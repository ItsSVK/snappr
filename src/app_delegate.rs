use cocoa::appkit::{NSApp, NSMenu, NSMenuItem, NSStatusBar, NSVariableStatusItemLength};
use cocoa::base::{id, nil, YES};
use cocoa::foundation::NSString;
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{msg_send, sel, sel_impl, class};
use std::sync::Once;
use std::path::Path;

use crate::hotkeys;
use crate::permissions;
use crate::storage;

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

        // Ensure notifications can show even when app is active
        decl.add_method(
            sel!(userNotificationCenter:shouldPresentNotification:),
            should_present_notification as extern "C" fn(&mut Object, Sel, id, id) -> bool,
        );

        // Handle notification activation (banner or action button)
        decl.add_method(
            sel!(userNotificationCenter:didActivateNotification:),
            did_activate_notification as extern "C" fn(&mut Object, Sel, id, id),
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
        // Check and request screen recording permission
        if !permissions::check_screen_recording_permission() {
            let _ = permissions::request_screen_recording_permission();
        }
        
        // Register global hotkeys
        if let Err(e) = hotkeys::register_hotkeys() {
            eprintln!("Failed to register hotkeys: {}", e);
        }
        
        // Set notification center delegate so banners appear even when active
        let center: id = msg_send![class!(NSUserNotificationCenter), defaultUserNotificationCenter];
        let delegate_id = this as *mut Object as id;
        let _: () = msg_send![center, setDelegate: delegate_id];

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

    // Try to load image from bundle resources first
    let bundle: id = msg_send![class!(NSBundle), mainBundle];
    let icon_name = NSString::alloc(nil).init_str("icon");
    let icon_type = NSString::alloc(nil).init_str("png");
    let mut image_path: id = msg_send![bundle, pathForResource:icon_name ofType:icon_type];
    
    // If not found in bundle (running directly), try project directory
    if image_path.is_null() {
        // Try common locations relative to current working directory
        let possible_paths = [
            "resources/icon.png",
            "icon.png",
            "../resources/icon.png",
            "../../resources/icon.png",
        ];
        
        for path_str in possible_paths.iter() {
            if Path::new(path_str).exists() {
                image_path = NSString::alloc(nil).init_str(path_str);
                break;
            }
        }
    }
    
    let mut use_text_fallback = true;
    
    if !image_path.is_null() {
        // Image found - try to load it
        let image: id = msg_send![class!(NSImage), alloc];
        let image: id = msg_send![image, initWithContentsOfFile: image_path];
        if !image.is_null() {
            // Resize image to menu bar size (standard is 18-22 points)
            let size = cocoa::foundation::NSSize::new(22.0, 22.0);
            let _: () = msg_send![image, setSize: size];
            let _: () = msg_send![image, setTemplate: YES];
            let _: () = msg_send![status_item, setImage: image];
            use_text_fallback = false;
        }
    }
    
    // Fallback to text if image not found or loading failed
    if use_text_fallback {
        let button: id = msg_send![status_item, button];
        let title = NSString::alloc(nil);
        let title = NSString::init_str(title, "📷");
        let _: () = msg_send![button, setTitle: title];
    }
    
    // Create menu
    let menu = NSMenu::new(nil);
    
    // Add "About" item
    let about_title = NSString::alloc(nil);
    let version_string = format!("Snappr v{}", env!("CARGO_PKG_VERSION"));
    let about_title = NSString::init_str(about_title, &version_string);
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

/// Always present notifications even when app is active
extern "C" fn should_present_notification(
    _this: &mut Object,
    _sel: Sel,
    _center: id,
    _notification: id,
) -> bool {
    true
}

/// Open the screenshots folder when notification is activated
extern "C" fn did_activate_notification(
    _this: &mut Object,
    _sel: Sel,
    _center: id,
    _notification: id,
) {
    unsafe {
        match storage::get_screenshots_dir() {
            Ok(path) => {
                if let Some(path_str) = path.to_str() {
                    let workspace: id = msg_send![class!(NSWorkspace), sharedWorkspace];
                    let ns_path = NSString::alloc(nil).init_str(path_str);
                    let _: () = msg_send![workspace, openFile: ns_path];
                }
            }
            Err(e) => {
                eprintln!("Failed to open screenshots folder: {}", e);
            }
        }
    }
}
