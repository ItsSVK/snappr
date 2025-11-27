use std::os::raw::{c_void, c_uint};
use std::sync::Once;
use anyhow::Result;

use crate::screenshot;
use crate::overlay;

type EventHotKeyRef = *mut c_void;
type EventHotKeyID = (u32, u32);

const ALT_KEY: u32 = 1 << 11;
const SHIFT_KEY: u32 = 1 << 9;
const KEY_3: u32 = 0x14;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn RegisterEventHotKey(
        key_code: c_uint,
        modifiers: c_uint,
        hotkey_id: EventHotKeyID,
        target: *mut c_void,
        options: c_uint,
        out_ref: *mut EventHotKeyRef,
    ) -> i32;
    
    fn GetApplicationEventTarget() -> *mut c_void;
    
    fn InstallEventHandler(
        target: *mut c_void,
        handler: *const c_void,
        num_types: c_uint,
        type_list: *const EventTypeSpec,
        user_data: *mut c_void,
        out_ref: *mut *mut c_void,
    ) -> i32;
    
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        desired_type: u32,
        actual_type: *mut u32,
        size: u32,
        actual_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    
    fn GetEventClass(event: *mut c_void) -> u32;
    fn GetEventKind(event: *mut c_void) -> u32;
}

#[repr(C)]
struct EventTypeSpec {
    event_class: u32,
    event_kind: u32,
}

const EVENT_CLASS_KEYBOARD: u32 = 1801812322; // 'keyb'
const EVENT_HOTKEY_PRESSED: u32 = 5; // kEventHotKeyPressed

static INIT_HOTKEYS: Once = Once::new();

// Store hotkey refs to identify which hotkey was pressed
static mut HOTKEY_REFS: Vec<(EventHotKeyRef, u32)> = Vec::new();

/// Register global hotkeys for screenshots
pub unsafe fn register_hotkeys() -> Result<()> {
    INIT_HOTKEYS.call_once(|| {
        let event_spec = EventTypeSpec {
            event_class: EVENT_CLASS_KEYBOARD,
            event_kind: EVENT_HOTKEY_PRESSED,
        };
        
        let target = GetApplicationEventTarget();
        let mut handler_ref: *mut c_void = std::ptr::null_mut();
        
        if InstallEventHandler(
            target,
            hotkey_handler as *const c_void,
            1,
            &event_spec,
            std::ptr::null_mut(),
            &mut handler_ref,
        ) != 0 {
            eprintln!("Failed to install event handler");
            return;
        }
        
        // Register Alt+Shift+A for fullscreen
        let mut hotkey_ref: EventHotKeyRef = std::ptr::null_mut();
        if RegisterEventHotKey(0x00, ALT_KEY | SHIFT_KEY, (0x4641, 1), target, 0, &mut hotkey_ref) == 0 {
            HOTKEY_REFS.push((hotkey_ref, 1));
        }
        
        // Register Alt+Shift+S for area selection
        let mut hotkey_ref: EventHotKeyRef = std::ptr::null_mut();
        if RegisterEventHotKey(0x01, ALT_KEY | SHIFT_KEY, (0x4153, 2), target, 0, &mut hotkey_ref) == 0 {
            HOTKEY_REFS.push((hotkey_ref, 2));
        }
        
        // Register Alt+Shift+3 for fullscreen
        let mut hotkey_ref: EventHotKeyRef = std::ptr::null_mut();
        if RegisterEventHotKey(KEY_3, ALT_KEY | SHIFT_KEY, (0x3333, 3), target, 0, &mut hotkey_ref) == 0 {
            HOTKEY_REFS.push((hotkey_ref, 3));
        }
    });
    
    Ok(())
}

/// Hotkey event handler callback
extern "C" fn hotkey_handler(
    _next_handler: *mut c_void,
    event: *mut c_void,
    _user_data: *mut c_void,
) -> i32 {
    unsafe {
        let (signature, id) = get_hotkey_info_from_event(event);
        let final_id = if id != 0 { id } else { 
            // Try to match by hotkey ref if GetEventParameter failed
            let mut matched_id = 0;
            let mut hotkey_ref: EventHotKeyRef = std::ptr::null_mut();
            if GetEventParameter(
                event,
                0x2D2D2D2Du32,
                0x686B7265u32,
                std::ptr::null_mut(),
                std::mem::size_of::<EventHotKeyRef>() as u32,
                std::ptr::null_mut(),
                &mut hotkey_ref as *mut _ as *mut c_void,
            ) == 0 && !hotkey_ref.is_null() {
                for (stored_ref, stored_id) in HOTKEY_REFS.iter() {
                    if *stored_ref == hotkey_ref {
                        matched_id = *stored_id;
                        break;
                    }
                }
            }
            matched_id
        };
        
        // Handle based on signature first, then fallback to ID
        // This prevents double-triggering when both signature and ID match
        if signature != 0 {
            match signature {
                0x4641 | 0x3333 => {
                    let _ = screenshot::capture_fullscreen();
                }
                0x4153 => {
                    let _ = overlay::show_selection_overlay();
                }
                _ => {}
            }
        } else {
            // Only use ID matching if signature is 0 (GetEventParameter failed)
            match final_id {
                1 | 3 => {
                    let _ = screenshot::capture_fullscreen();
                }
                2 => {
                    let _ = overlay::show_selection_overlay();
                }
                _ => {}
            }
        }
    }
    0
}

/// Extract hotkey signature and ID from Carbon event
unsafe fn get_hotkey_info_from_event(event: *mut c_void) -> (u32, u32) {
    #[repr(C)]
    struct EventHotKeyIDStruct {
        signature: u32,
        id: u32,
    }
    
    if GetEventClass(event) != EVENT_CLASS_KEYBOARD || GetEventKind(event) != EVENT_HOTKEY_PRESSED {
        return (0, 0);
    }
    
    let mut hotkey_id = EventHotKeyIDStruct { signature: 0, id: 0 };
    
    if GetEventParameter(
        event,
        0x2D2D2D2Du32,
        0x686B6964u32,
        std::ptr::null_mut(),
        std::mem::size_of::<EventHotKeyIDStruct>() as u32,
        std::ptr::null_mut(),
        &mut hotkey_id as *mut _ as *mut c_void,
    ) != 0 {
        return (0, 0);
    }
    
    (hotkey_id.signature, hotkey_id.id)
}
