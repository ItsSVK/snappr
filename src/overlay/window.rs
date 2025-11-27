use cocoa::appkit::{NSWindow, NSWindowStyleMask, NSBackingStoreType, NSScreen};
use cocoa::base::{id, nil, YES, NO};
use cocoa::foundation::NSRect;
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;
use std::sync::atomic::{AtomicBool, Ordering};

use super::selection_view;

// Track if an overlay is currently active
static OVERLAY_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Create and show the transparent selection overlay window
pub unsafe fn create_and_show_overlay() -> Result<()> {
    // Use compare_and_swap to atomically check and set the flag
    // This prevents race conditions where multiple calls pass the check
    if OVERLAY_ACTIVE.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return Ok(()); // Overlay already active, don't create another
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
    
    Ok(())
}

/// Mark overlay as inactive (called when overlay is closed)
pub unsafe fn mark_overlay_inactive() {
    OVERLAY_ACTIVE.store(false, Ordering::Release);
}
