use cocoa::base::{id, nil, YES};
use cocoa::foundation::{NSRect, NSPoint, NSSize};
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel};
use objc::{msg_send, sel, sel_impl, class};
use std::sync::Once;

use crate::screenshot;
use crate::utils;
use crate::overlay::window;

// Global state for selection
static mut SELECTION_START: (f64, f64) = (0.0, 0.0);
static mut SELECTION_END: (f64, f64) = (0.0, 0.0);
static mut IS_SELECTING: bool = false;

/// Create a custom NSView for handling selection
pub unsafe fn create_selection_view(frame: NSRect) -> id {
    let view: id = msg_send![get_selection_view_class(), alloc];
    let view: id = msg_send![view, initWithFrame: frame];
    
    // Make sure the view redraws to show the dim overlay immediately
    let _: () = msg_send![view, setNeedsDisplay: YES];
    
    view
}

/// Get or create the SelectionView class
unsafe fn get_selection_view_class() -> &'static Class {
    static INIT: Once = Once::new();
    static mut CLASS: Option<&'static Class> = None;
    
    INIT.call_once(|| {
        let superclass = class!(NSView);
        let mut decl = ClassDecl::new("SnapprSelectionView", superclass).unwrap();
        
        // Add mouse event handlers
        decl.add_method(
            sel!(mouseDown:),
            mouse_down as extern "C" fn(&mut Object, Sel, id),
        );
        
        decl.add_method(
            sel!(mouseDragged:),
            mouse_dragged as extern "C" fn(&mut Object, Sel, id),
        );
        
        decl.add_method(
            sel!(mouseUp:),
            mouse_up as extern "C" fn(&mut Object, Sel, id),
        );
        
        decl.add_method(
            sel!(drawRect:),
            draw_rect as extern "C" fn(&mut Object, Sel, NSRect),
        );
        
        // Make sure the view is opaque where we draw the dim overlay
        decl.add_method(
            sel!(isOpaque),
            is_opaque as extern "C" fn(&Object, Sel) -> bool,
        );
        
        decl.add_method(
            sel!(acceptsFirstResponder),
            accepts_first_responder as extern "C" fn(&Object, Sel) -> bool,
        );
        
        decl.add_method(
            sel!(keyDown:),
            key_down as extern "C" fn(&mut Object, Sel, id),
        );
        
        CLASS = Some(decl.register());
    });
    
    CLASS.unwrap()
}

/// Handle mouse down event - start selection
extern "C" fn mouse_down(this: &mut Object, _sel: Sel, event: id) {
    unsafe {
        let location: NSPoint = msg_send![event, locationInWindow];
        SELECTION_START = (location.x, location.y);
        SELECTION_END = (location.x, location.y);
        IS_SELECTING = true;
        
        // Redraw to show dim overlay and selection
        let _: () = msg_send![this, setNeedsDisplay: YES];
    }
}

/// Handle mouse dragged event - update selection
extern "C" fn mouse_dragged(this: &mut Object, _sel: Sel, event: id) {
    unsafe {
        if IS_SELECTING {
            let location: NSPoint = msg_send![event, locationInWindow];
            SELECTION_END = (location.x, location.y);
            
            let _: () = msg_send![this, setNeedsDisplay: YES];
        }
    }
}

/// Handle mouse up event - complete selection and capture
extern "C" fn mouse_up(this: &mut Object, _sel: Sel, event: id) {
    unsafe {
        if IS_SELECTING {
            let location: NSPoint = msg_send![event, locationInWindow];
            SELECTION_END = (location.x, location.y);
            IS_SELECTING = false;
            
            // Calculate selection rectangle first (before closing window)
            let (x, y, width, height) = utils::normalize_rect(
                SELECTION_START.0,
                SELECTION_START.1,
                SELECTION_END.0,
                SELECTION_END.1,
            );
            
            // Get the window and hide it BEFORE taking screenshot
            let window: id = msg_send![this, window];
            
            // Only capture if there's a meaningful selection (at least 5x5 pixels)
            if width > 5.0 && height > 5.0 {
                // Use the overlay window's own frame for the coordinate flip - it exactly
                // covers the target screen, so this is correct on any display, not just
                // the main one (unlike looking up NSScreen::mainScreen here).
                let window_frame: NSRect = msg_send![window, frame];

                // Convert coordinates (macOS has origin at bottom-left)
                let screen_y = window_frame.size.height - y - height;

                let _: () = msg_send![window, orderOut: nil];
                let _: () = msg_send![window, close];
                window::mark_overlay_inactive();

                if let Err(e) = screenshot::capture_area(x, screen_y, width, height) {
                    eprintln!("Failed to capture area: {}", e);
                    crate::notification::show_error_alert(&format!("Couldn't capture screenshot:\n{}", e));
                }
            } else {
                let _: () = msg_send![window, orderOut: nil];
                let _: () = msg_send![window, close];
                window::mark_overlay_inactive();
            }
        }
    }
}

/// Draw the selection rectangle with dimmed background
extern "C" fn draw_rect(this: &mut Object, _sel: Sel, _dirty_rect: NSRect) {
    unsafe {
        // Get the view's bounds (full screen)
        let bounds: NSRect = msg_send![this, bounds];
        
        // Dim color (dark semi-transparent)
        let dim_color: id = msg_send![class!(NSColor), colorWithRed:0.0 green:0.0 blue:0.0 alpha:0.6];
        let _: () = msg_send![dim_color, setFill];
        
        if IS_SELECTING {
            // Draw selection rectangle
            let (x, y, width, height) = utils::normalize_rect(
                SELECTION_START.0,
                SELECTION_START.1,
                SELECTION_END.0,
                SELECTION_END.1,
            );
            
            let selection_rect = NSRect::new(
                NSPoint::new(x, y),
                NSSize::new(width, height),
            );
            
            // Draw dim overlay in 4 rectangles around the selection (top, bottom, left, right)
            // This creates a "spotlight" effect where the selection area is clear
            
            // Top rectangle
            if y + height < bounds.size.height {
                let top_rect = NSRect::new(
                    NSPoint::new(0.0, y + height),
                    NSSize::new(bounds.size.width, bounds.size.height - (y + height)),
                );
                let top_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: top_rect];
                let _: () = msg_send![top_path, fill];
            }
            
            // Bottom rectangle
            if y > 0.0 {
                let bottom_rect = NSRect::new(
                    NSPoint::new(0.0, 0.0),
                    NSSize::new(bounds.size.width, y),
                );
                let bottom_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: bottom_rect];
                let _: () = msg_send![bottom_path, fill];
            }
            
            // Left rectangle
            if x > 0.0 {
                let left_rect = NSRect::new(
                    NSPoint::new(0.0, y),
                    NSSize::new(x, height),
                );
                let left_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: left_rect];
                let _: () = msg_send![left_path, fill];
            }
            
            // Right rectangle
            if x + width < bounds.size.width {
                let right_rect = NSRect::new(
                    NSPoint::new(x + width, y),
                    NSSize::new(bounds.size.width - (x + width), height),
                );
                let right_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: right_rect];
                let _: () = msg_send![right_path, fill];
            }
            
            // Draw selection rectangle border (white with good visibility)
            let border_color: id = msg_send![class!(NSColor), colorWithRed:1.0 green:1.0 blue:1.0 alpha:1.0];
            let _: () = msg_send![border_color, setStroke];
            
            let border_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: selection_rect];
            let _: () = msg_send![border_path, setLineWidth: 2.0];
            let _: () = msg_send![border_path, stroke];
        } else {
            // No selection yet - draw dim overlay covering entire screen
            let full_rect = NSRect::new(
                NSPoint::new(bounds.origin.x, bounds.origin.y),
                NSSize::new(bounds.size.width, bounds.size.height),
            );
            let full_path: id = msg_send![class!(NSBezierPath), bezierPathWithRect: full_rect];
            let _: () = msg_send![full_path, fill];
        }
    }
}

/// Accept first responder to receive keyboard events
extern "C" fn accepts_first_responder(_this: &Object, _sel: Sel) -> bool {
    true
}

/// Make view opaque so the dim overlay is visible
extern "C" fn is_opaque(_this: &Object, _sel: Sel) -> bool {
    true
}

/// Handle key down events (for Escape key to cancel)
extern "C" fn key_down(this: &mut Object, _sel: Sel, event: id) {
    unsafe {
        // Get key code from NSEvent (Escape key = 53)
        let key_code: u16 = msg_send![event, keyCode];
        
        if key_code == 53 { // Escape key
            let window: id = msg_send![this, window];
            let _: () = msg_send![window, orderOut: nil];
            let _: () = msg_send![window, close];
            window::mark_overlay_inactive();
            IS_SELECTING = false;
        }
    }
}
