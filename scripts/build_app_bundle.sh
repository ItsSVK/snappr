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

# Copy Info.plist
cp "resources/Info.plist" "${CONTENTS_DIR}/Info.plist"

# Copy icon if it exists
if [ -f "resources/icon.png" ]; then
    cp "resources/icon.png" "${RESOURCES_DIR}/icon.png"
fi

# Code sign the app bundle with entitlements (required for screen recording)
# This is required for screen recording to work properly when run from /Applications
echo "Code signing app bundle with entitlements..."
if [ -f "resources/entitlements.plist" ]; then
    # Sign with entitlements
    codesign --force --deep --sign - --entitlements "resources/entitlements.plist" "${BUNDLE_DIR}" 2>/dev/null || {
        echo "⚠️  Warning: Code signing with entitlements failed. Trying without deep option..."
        codesign --force --sign - --entitlements "resources/entitlements.plist" "${BUNDLE_DIR}" 2>/dev/null || {
            echo "⚠️  Warning: Code signing failed. Trying without entitlements..."
            codesign --force --sign - "${BUNDLE_DIR}" 2>/dev/null || {
                echo "⚠️  Warning: Code signing not available. App may need manual signing."
            }
        }
    }
else
    # Sign without entitlements if file doesn't exist
    codesign --force --deep --sign - "${BUNDLE_DIR}" 2>/dev/null || {
        codesign --force --sign - "${BUNDLE_DIR}" 2>/dev/null || {
            echo "⚠️  Warning: Code signing not available."
        }
    }
fi

# Verify the bundle structure
echo ""
echo "Verifying bundle structure..."
if [ -f "${CONTENTS_DIR}/Info.plist" ] && [ -f "${MACOS_DIR}/snappr" ]; then
    echo "✅ Bundle structure is correct"
else
    echo "❌ Bundle structure is incomplete"
    exit 1
fi

echo ""
echo "✅ App bundle created at: ${BUNDLE_DIR}"
echo ""
echo "To run the app:"
echo "  open ${BUNDLE_DIR}"
echo ""
echo "To install to Applications:"
echo "  cp -r ${BUNDLE_DIR} /Applications/"
echo ""
echo "Note: After installing, you may need to grant Screen Recording permission"
echo "      in System Settings > Privacy & Security > Screen Recording"
