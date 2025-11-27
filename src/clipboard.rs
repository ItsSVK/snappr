use cocoa::appkit::NSPasteboard;
use cocoa::base::{id, nil};
use cocoa::foundation::NSArray;
use core_graphics::image::CGImage;
use foreign_types::ForeignType;
use objc::{msg_send, sel, sel_impl, class};
use anyhow::Result;

/// Copy an image to the system clipboard
pub unsafe fn copy_image_to_clipboard(cg_image: &CGImage) -> Result<()> {
    // Get the general pasteboard
    let pasteboard: id = NSPasteboard::generalPasteboard(nil);
    
    // Clear existing contents
    let _: () = msg_send![pasteboard, clearContents];
    
    // Convert CGImage to NSImage
    let ns_image = cgimage_to_nsimage(cg_image)?;
    
    // Create array with the image
    let objects = NSArray::arrayWithObject(nil, ns_image);
    
    let success: bool = msg_send![pasteboard, writeObjects: objects];
    
    if success {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Failed to write image to clipboard"))
    }
}

/// Convert CGImage to NSImage
unsafe fn cgimage_to_nsimage(cg_image: &CGImage) -> Result<id> {
    let width = cg_image.width();
    let height = cg_image.height();
    
    // Create NSImage with size
    let size = cocoa::foundation::NSSize::new(width as f64, height as f64);
    let ns_image: id = msg_send![class!(NSImage), alloc];
    let ns_image: id = msg_send![ns_image, initWithSize: size];
    
    // Create NSBitmapImageRep from CGImage
    let ns_bitmap: id = msg_send![class!(NSBitmapImageRep), alloc];
    let ns_bitmap: id = msg_send![ns_bitmap, initWithCGImage: cg_image.as_ptr()];
    
    // Add representation to NSImage
    let _: () = msg_send![ns_image, addRepresentation: ns_bitmap];
    
    Ok(ns_image)
}
