#!/bin/bash

# Build script to create macOS .app bundle for Snappr

set -e

echo "Building Snappr..."

# Build the release binary
cargo build --release

# Define paths
APP_NAME="Snappr"
BUNDLE_DIR="target/release/${APP_NAME}.app"
CONTENTS_DIR="${BUNDLE_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

# Clean previous bundle
rm -rf "${BUNDLE_DIR}"

# Create bundle structure
mkdir -p "${MACOS_DIR}"
mkdir -p "${RESOURCES_DIR}"

# Copy binary
cp "target/release/snappr" "${MACOS_DIR}/snappr"
chmod +x "${MACOS_DIR}/snappr"

# Strip symbols to reduce bundle size (keeps binary smaller)
strip "${MACOS_DIR}/snappr" || true

# Copy Info.plist
cp "resources/Info.plist" "${CONTENTS_DIR}/Info.plist"

# Copy icon if it exists
if [ -f "resources/icon.png" ]; then
    cp "resources/icon.png" "${RESOURCES_DIR}/icon.png"
fi

# Copy ScreenCapture.aif sound file if it exists
if [ -f "resources/ScreenCapture.aif" ]; then
    cp "resources/ScreenCapture.aif" "${RESOURCES_DIR}/ScreenCapture.aif"
fi

echo "✅ App bundle created at: ${BUNDLE_DIR}"
echo ""
echo "To run the app:"
echo "  open ${BUNDLE_DIR}"
echo ""
echo "To install to Applications:"
echo "  cp -r ${BUNDLE_DIR} /Applications/"
