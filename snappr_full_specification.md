
# Minimal Native macOS Screenshot Utility – Project Specification

## Overview
This document defines the complete technical specification for building a **lightweight macOS screenshot utility** written entirely in **Rust**, using native macOS frameworks such as **AppKit**, **CoreGraphics**, and **Carbon** via Rust FFI.

The app focuses on **speed**, **minimal UI**, and **background operation**, providing Shottr-like performance with only basic screenshot features.

---

## Core Features

### 1. Fullscreen Screenshot
- Triggered via a global hotkey.
- Captures the entire screen using CoreGraphics.
- Automatically saved to disk.
- Automatically copied to the clipboard.

### 2. Area Selection Screenshot
- Triggered via a global hotkey.
- Displays a transparent borderless selection overlay (similar to macOS `Cmd+Shift+4` behavior).
- User clicks and drags to select a rectangle.
- The selected region is captured and saved + copied to clipboard.
- Overlay disappears immediately after capture.

### 3. Background Operation
- App runs silently in the background.
- No visible UI windows.
- Optional menu bar icon for Quit/Preferences.
- Auto-start at system login.

### 4. Image Output
- Screenshots saved to `~/Documents/Screenshots/Snappr/`.
- PNG format.
- Timestamped filenames: `Screenshot-YYYYMMDD-HHMMSS.png`.
- Copy to clipboard using `NSPasteboard`.

### 5. System Integration
- Global hotkeys via Carbon API.
- Screen Recording permissions.
- Auto-launch via LaunchAgent or ServiceManagement.

---

## Technology Stack

### Language
Rust (stable)

### macOS APIs (via FFI)
- AppKit
- CoreGraphics
- CoreFoundation
- Carbon HotKey API
- NSPasteboard
- NSWindow / NSView
- CGDisplayCreateImage / CGImage cropping

### Rust Crates
- `cocoa`
- `objc`
- `core-graphics`
- `core-foundation`
- `dirs`
- `image` (optional)
- `anyhow`
- `thiserror`

---

## App Architecture

```
snappr/
 ├─ src/
 │   ├─ main.rs
 │   ├─ app_delegate.rs
 │   ├─ hotkeys.rs
 │   ├─ screenshot.rs
 │   ├─ clipboard.rs
 │   ├─ storage.rs
 │   ├─ permissions.rs
 │   ├─ utils.rs
 │   └─ overlay/
 │       ├─ mod.rs
 │       ├─ window.rs
 │       └─ selection_view.rs
 ├─ resources/
 │   ├─ Info.plist
 │   └─ icon.png (optional)
 ├─ scripts/
 │   ├─ generate_launch_agent.sh
 │   └─ build_app_bundle.sh
 └─ Cargo.toml
```

---

## Detailed Requirements

### 1. Cocoa Application Initialization
- Initialize an `NSApplication`.
- Set activation policy to **Accessory** (hidden dock icon).
- Implement a custom AppDelegate using Rust + Objective-C via FFI.
- Register global hotkeys in `applicationDidFinishLaunching:`.

---

### 2. Global Hotkeys (Carbon API)

Use the Carbon function:

```
RegisterEventHotKey
```

Registered hotkeys:

| Hotkey | Action |
|--------|--------|
| Cmd + Shift + 3 | Fullscreen Screenshot |
| Cmd + Shift + 4 | Area Selection Screenshot |

Requirements:
- Must work globally, even when app is backgrounded.
- Must map events to Rust callbacks.

---

### 3. Fullscreen Screenshot

Use:

```rust
CGDisplayCreateImage(CGMainDisplayID());
```

Steps:
1. Capture screen into a CGImage.
2. Encode PNG (via Image I/O or Rust `image` crate).
3. Save to disk.
4. Copy image to clipboard.

Support for:
- Retina scaling
- Multiple monitors (optional v1)

---

### 4. Area Selection Overlay

Create a **transparent fullscreen window** using:

- `NSWindow`
- Borderless mask
- Clear background
- Opaque = false
- Level above regular windows

Contains custom `NSView` that handles:

- `mouseDown`
- `mouseDragged`
- `mouseUp`
- Drawing selection rectangle in real time

After dragging:
- Convert NSView rect to screen coordinates
- Produce a CGRect for cropping
- Close overlay window
- Capture + crop + save + clipboard

---

### 5. Image Cropping

Use:

```
CGImageCreateWithImageInRect()
```

Steps:
- Capture full screenshot first
- Crop based on selection CGRect
- Encode PNG
- Save & clipboard

Handles:
- Coordinate transforms
- Retina vs non-Retina
- Multi-screen mapping

---

### 6. Clipboard Integration

Use `NSPasteboard`:

```rust
let pb = NSPasteboard::generalPasteboard();
pb.clearContents();
pb.writeObjects(&[nsimage]);
```

Convert CGImage to NSImage before write.

---

### 7. Saving Pipeline

Directory:  
`~/Documents/Screenshots/Snappr`

Filename format:  
`Screenshot-YYYYMMDD-HHMMSS.png`

Ensure directory exists using:

```rust
std::fs::create_dir_all()
```

---

### 8. Permissions Handling

macOS requires Screen Recording permission.  
Use APIs:

- `CGPreflightScreenCaptureAccess()`
- `CGRequestScreenCaptureAccess()` (if available)

If not granted:
- Show alert
- Open System Settings to Screen Recording pane

---

### 9. Auto-launch at Login

### Option A: LaunchAgent (simple)
Write plist to:

```
~/Library/LaunchAgents/com.snappr.agent.plist
```

Values:
- `RunAtLoad = true`
- `ProgramArguments = /path/to/snappr`

### Option B: SMLoginItemSetEnabled
More native, optional for v1.

---

### 10. App Bundle Packaging

Generate:

```
snappr.app/
  Contents/
    Info.plist
    MacOS/snappr
    Resources/icon.png
```

Include keys like:

- `CFBundleName`
- `LSBackgroundOnly`
- `NSHighResolutionCapable`

---

## Development Milestones

### Milestone 1 — Project Bootstrapping
- Cargo project
- Dependencies
- NSApplication, AppDelegate setup
- Menu bar item

### Milestone 2 — Fullscreen Screenshot
- CGDisplay capture
- PNG encoding
- Save
- Clipboard

### Milestone 3 — Hotkeys
- Carbon registration
- Callback handlers

### Milestone 4 — Selection Overlay
- Borderless window
- Selection view
- Mouse tracking
- Cropping

### Milestone 5 — Permissions
- Detection
- Prompt

### Milestone 6 — Auto-launch
- LaunchAgent script

### Milestone 7 — Packaging
- `.app` bundle
- Build script

---

## Non-Functional Requirements

### Performance
- Capture < 50 ms
- Startup < 5 ms
- Memory < 50 MB
- Binary < 10 MB

### Reliability
- Works on multi-monitor setups
- Handles Retina scaling
- Robust against denied permissions

---

## Future Enhancements
- Customizable hotkeys
- Annotation panel
- Uploading to cloud endpoints
- Screenshot history viewer
- Optional Tauri UI for settings

---

## Instructions for AI Tools

This spec must be used to generate:

1. Full project scaffold  
2. All Rust source modules  
3. All Objective-C FFI bindings  
4. Overlay window implementation  
5. Screenshot pipeline  
6. Clipboard module  
7. Storage module  
8. Permissions handler  
9. LaunchAgent script  
10. App bundle build script  
11. README.md  

Start by generating:

- `main.rs`
- `app_delegate.rs`
- `hotkeys.rs`

Then proceed iteratively.

---
