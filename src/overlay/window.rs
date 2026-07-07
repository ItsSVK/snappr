use cocoa::appkit::{NSWindow, NSWindowStyleMask, NSBackingStoreType, NSScreen};
use cocoa::base::{id, nil, YES, NO};
use cocoa::foundation::{NSRect, NSString};
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;
use core_graphics::display::CGDisplay;
use std::sync::atomic::{AtomicBool, Ordering};

use super::selection_view;

// Track if an overlay is currently active
static OVERLAY_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Create and show the transparent selection overlay window on the given display
pub unsafe fn create_and_show_overlay(display: &CGDisplay) -> Result<()> {
    // Use compare_and_swap to atomically check and set the flag
    // This prevents race conditions where multiple calls pass the check
    if OVERLAY_ACTIVE.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire).is_err() {
        return Ok(()); // Overlay already active, don't create another
    }

    // Get the frame of the screen matching the captured display (not always the main
    // screen - on a multi-monitor setup the cursor, and therefore the capture, may be on
    // a secondary display)
    let screen = nsscreen_for_display(display.id);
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

/// Find the NSScreen matching a CGDirectDisplayID, falling back to the main screen if no
/// match is found (e.g. the display was disconnected between lookup and this call)
unsafe fn nsscreen_for_display(display_id: u32) -> id {
    let screens: id = msg_send![class!(NSScreen), screens];
    let count: usize = msg_send![screens, count];

    for i in 0..count {
        let screen: id = msg_send![screens, objectAtIndex: i];
        let device_description: id = msg_send![screen, deviceDescription];
        let key = NSString::alloc(nil).init_str("NSScreenNumber");
        let number: id = msg_send![device_description, objectForKey: key];

        if !number.is_null() {
            let screen_number: u32 = msg_send![number, unsignedIntValue];
            if screen_number == display_id {
                return screen;
            }
        }
    }

    NSScreen::mainScreen(nil)
}

/// Mark overlay as inactive (called when overlay is closed)
pub unsafe fn mark_overlay_inactive() {
    OVERLAY_ACTIVE.store(false, Ordering::Release);
}
