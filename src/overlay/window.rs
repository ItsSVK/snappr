use cocoa::appkit::{NSWindow, NSWindowStyleMask, NSBackingStoreType, NSScreen};
use cocoa::base::{id, nil, YES, NO};
use cocoa::foundation::NSRect;
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;
use std::sync::atomic::{AtomicPtr, Ordering};

use super::selection_view;

// Track the active overlay window to prevent multiple overlays
static ACTIVE_OVERLAY: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Create and show the transparent selection overlay window
pub unsafe fn create_and_show_overlay() -> Result<()> {
    // Check if an overlay is already active
    let existing_overlay = ACTIVE_OVERLAY.load(Ordering::Acquire);
    if !existing_overlay.is_null() {
        // Close the existing overlay first
        let window: id = existing_overlay as id;
        let _: () = msg_send![window, orderOut: nil];
        let _: () = msg_send![window, close];
        ACTIVE_OVERLAY.store(std::ptr::null_mut(), Ordering::Release);
    }
    // Get the main screen frame
    let screen: id = NSScreen::mainScreen(nil);
    let screen_frame: NSRect = msg_send![screen, frame];
    
    // Create a borderless, transparent window covering the entire screen
    let window: id = NSWindow::alloc(nil);
    let window: id = msg_send![window,
        initWithContentRect:screen_frame
        styleMask:NSWindowStyleMask::NSBorderlessWindowMask
        backing:NSBackingStoreType::NSBackingStoreBuffered
        defer:NO
    ];
    
    // Configure window properties - we want it to be visible for the dim overlay
    let _: () = msg_send![window, setOpaque: NO];
    // Background can be clear since the view will draw the dim overlay
    let _: () = msg_send![window, setBackgroundColor: cocoa::appkit::NSColor::clearColor(nil)];
    let _: () = msg_send![window, setLevel: 3]; // NSFloatingWindowLevel
    let _: () = msg_send![window, setIgnoresMouseEvents: NO];
    let _: () = msg_send![window, setAcceptsMouseMovedEvents: YES];
    // Make sure window can display the dim overlay
    let _: () = msg_send![window, setHasShadow: NO];
    
    // Create and set the selection view
    let selection_view = selection_view::create_selection_view(screen_frame);
    let _: () = msg_send![window, setContentView: selection_view];
    
    let _: () = msg_send![window, makeKeyAndOrderFront: nil];
    let _: () = msg_send![window, orderFrontRegardless];
    
    // Store the window pointer to track it
    ACTIVE_OVERLAY.store(window as *mut std::ffi::c_void, Ordering::Release);
    
    Ok(())
}

/// Close the active overlay window (called when selection is complete or cancelled)
pub unsafe fn close_active_overlay() {
    let overlay_ptr = ACTIVE_OVERLAY.swap(std::ptr::null_mut(), Ordering::AcqRel);
    if !overlay_ptr.is_null() {
        let window: id = overlay_ptr as id;
        let _: () = msg_send![window, orderOut: nil];
        let _: () = msg_send![window, close];
    }
}
