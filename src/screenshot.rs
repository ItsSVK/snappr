use core_graphics::display::CGDisplay;
use core_graphics::geometry::{CGRect, CGPoint, CGSize};
use core_graphics::image::CGImage;
use anyhow::{Result, Context};
use image::{ImageBuffer, RgbaImage};
use std::io::Cursor;
use foreign_types::ForeignType;

use crate::storage;
use crate::clipboard;

// Store pre-captured screenshot for area selection (captured before overlay is shown)
// Using a raw pointer since CGImage is not Send/Sync
static mut PRE_CAPTURED_SCREENSHOT: Option<*mut core_graphics::sys::CGImage> = None;

/// Capture a fullscreen screenshot
pub unsafe fn capture_fullscreen() -> Result<()> {
    let display = get_display_with_cursor();
    
    // Use CGDisplayCreateImage directly for better compatibility with app bundles
    // This captures the entire display including all windows
    extern "C" {
        fn CGDisplayCreateImage(display_id: u32) -> *mut core_graphics::sys::CGImage;
    }
    
    let cg_image_ptr = CGDisplayCreateImage(display.id);
    if cg_image_ptr.is_null() {
        // Fallback to screenshot method if CGDisplayCreateImage fails
        let bounds = display.bounds();
        let cg_image = CGDisplay::screenshot(
            bounds,
            core_graphics::display::kCGWindowListOptionOnScreenOnly,
            core_graphics::display::kCGWindowImageDefault,
            display.id,
        ).context("Failed to capture screen")?;
        
        let png_data = cgimage_to_png(&cg_image)?;
        storage::save_screenshot(&png_data)?;
        clipboard::copy_image_to_clipboard(&cg_image)?;
        return Ok(());
    }
    
    let cg_image = CGImage::from_ptr(cg_image_ptr);
    
    let png_data = cgimage_to_png(&cg_image)?;
    storage::save_screenshot(&png_data)?;
    clipboard::copy_image_to_clipboard(&cg_image)?;
    
    // Release the image created by CGDisplayCreateImage
    extern "C" {
        fn CGImageRelease(image: *mut core_graphics::sys::CGImage);
    }
    CGImageRelease(cg_image_ptr);
    
    Ok(())
}

/// Pre-capture the screen before showing overlay (to avoid capturing the overlay itself)
pub unsafe fn pre_capture_screen() -> Result<()> {
    let display = get_display_with_cursor();
    
    // Use CGDisplayCreateImage directly for better compatibility
    extern "C" {
        fn CGDisplayCreateImage(display_id: u32) -> *mut core_graphics::sys::CGImage;
    }
    
    let cg_image_ptr = CGDisplayCreateImage(display.id);
    if cg_image_ptr.is_null() {
        // Fallback to screenshot method
        let bounds = display.bounds();
        let full_image = CGDisplay::screenshot(
            bounds,
            core_graphics::display::kCGWindowListOptionOnScreenOnly,
            core_graphics::display::kCGWindowImageDefault,
            display.id,
        ).context("Failed to pre-capture screen")?;
        
        extern "C" {
            fn CGImageRetain(image: *mut core_graphics::sys::CGImage) -> *mut core_graphics::sys::CGImage;
        }
        if let Some(old_ptr) = PRE_CAPTURED_SCREENSHOT {
            extern "C" {
                fn CGImageRelease(image: *mut core_graphics::sys::CGImage);
            }
            CGImageRelease(old_ptr);
        }
        PRE_CAPTURED_SCREENSHOT = Some(CGImageRetain(full_image.as_ptr()));
        return Ok(());
    }
    
    extern "C" {
        fn CGImageRetain(image: *mut core_graphics::sys::CGImage) -> *mut core_graphics::sys::CGImage;
        fn CGImageRelease(image: *mut core_graphics::sys::CGImage);
    }
    
    // Retain the image so we can use it later
    let retained_ptr = CGImageRetain(cg_image_ptr);
    
    if let Some(old_ptr) = PRE_CAPTURED_SCREENSHOT {
        CGImageRelease(old_ptr);
    }
    
    PRE_CAPTURED_SCREENSHOT = Some(retained_ptr);
    Ok(())
}

/// Capture a specific area of the screen
pub unsafe fn capture_area(x: f64, y: f64, width: f64, height: f64) -> Result<()> {
    let full_image = if let Some(img_ptr) = PRE_CAPTURED_SCREENSHOT {
        let img = CGImage::from_ptr(img_ptr);
        PRE_CAPTURED_SCREENSHOT = None;
        img
    } else {
        let display = get_display_with_cursor();
        let bounds = display.bounds();
        CGDisplay::screenshot(
            bounds,
            core_graphics::display::kCGWindowListOptionOnScreenOnly,
            core_graphics::display::kCGWindowImageDefault,
            display.id,
        ).context("Failed to capture screen")?
    };
    
    let scale_factor = get_display_scale_factor();
    let crop_rect = CGRect::new(
        &CGPoint::new(x * scale_factor, y * scale_factor),
        &CGSize::new(width * scale_factor, height * scale_factor),
    );
    
    let cropped_image = full_image.cropped(crop_rect)
        .context("Failed to crop image")?;
    
    let png_data = cgimage_to_png(&cropped_image)?;
    storage::save_screenshot(&png_data)?;
    clipboard::copy_image_to_clipboard(&cropped_image)?;
    
    Ok(())
}

/// Convert CGImage to PNG bytes
fn cgimage_to_png(cg_image: &CGImage) -> Result<Vec<u8>> {
    let width = cg_image.width();
    let height = cg_image.height();
    
    // Get raw pixel data from CGImage
    let data = cg_image.data();
    let bytes_per_row = cg_image.bytes_per_row();
    let raw_data = data.bytes();
    
    // Create RGBA image buffer
    let mut img_buffer: RgbaImage = ImageBuffer::new(width as u32, height as u32);
    
    // Copy pixel data
    for y in 0..height {
        for x in 0..width {
            let offset = (y * bytes_per_row + x * 4) as usize;
            if offset + 3 < raw_data.len() {
                let pixel = image::Rgba([
                    raw_data[offset + 2], // R (CGImage is BGRA)
                    raw_data[offset + 1], // G
                    raw_data[offset],     // B
                    raw_data[offset + 3], // A
                ]);
                img_buffer.put_pixel(x as u32, y as u32, pixel);
            }
        }
    }
    
    // Encode as PNG
    let mut png_data = Vec::new();
    {
        let mut cursor = Cursor::new(&mut png_data);
        img_buffer.write_to(&mut cursor, image::ImageOutputFormat::Png)
            .context("Failed to encode PNG")?;
    }
    
    Ok(png_data)
}

/// Get the display scale factor (1.0 for non-Retina, 2.0 for Retina)
fn get_display_scale_factor() -> f64 {
    unsafe {
        let screen: cocoa::base::id = cocoa::appkit::NSScreen::mainScreen(cocoa::base::nil);
        let scale: f64 = cocoa::appkit::NSScreen::backingScaleFactor(screen);
        scale
    }
}

/// Get the display where the mouse cursor is currently located
unsafe fn get_display_with_cursor() -> CGDisplay {
    // Get mouse cursor location
    extern "C" {
        fn CGEventCreate(source: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn CGEventGetLocation(event: *mut std::ffi::c_void) -> CGPoint;
        fn CFRelease(cf: *mut std::ffi::c_void);
    }
    
    let event = CGEventCreate(std::ptr::null_mut());
    let cursor_location = CGEventGetLocation(event);
    CFRelease(event);
    
    // Get all active displays
    let max_displays = 32;
    let mut display_ids: Vec<u32> = vec![0; max_displays];
    let mut display_count: u32 = 0;
    
    extern "C" {
        fn CGGetActiveDisplayList(
            max_displays: u32,
            active_displays: *mut u32,
            display_count: *mut u32,
        ) -> i32;
    }
    
    let status = CGGetActiveDisplayList(
        max_displays as u32,
        display_ids.as_mut_ptr(),
        &mut display_count,
    );
    
    if status != 0 {
        return CGDisplay::main();
    }
    
    for i in 0..display_count as usize {
        let display = CGDisplay::new(display_ids[i]);
        let bounds = display.bounds();
        
        if cursor_location.x >= bounds.origin.x
            && cursor_location.x < bounds.origin.x + bounds.size.width
            && cursor_location.y >= bounds.origin.y
            && cursor_location.y < bounds.origin.y + bounds.size.height
        {
            return display;
        }
    }
    
    CGDisplay::main()
}
