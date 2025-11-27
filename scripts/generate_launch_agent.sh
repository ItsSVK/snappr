#!/bin/bash

# Generate LaunchAgent plist for auto-start at login

set -e

# Get the absolute path to the app bundle
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
APP_BUNDLE="${PROJECT_DIR}/target/release/Snappr.app"

# Check if app bundle exists
if [ ! -d "$APP_BUNDLE" ]; then
    echo "❌ Error: App bundle not found at ${APP_BUNDLE}"
    echo "Please run ./scripts/build_app_bundle.sh first"
    exit 1
fi

# LaunchAgent directory and plist path
LAUNCH_AGENTS_DIR="${HOME}/Library/LaunchAgents"
PLIST_PATH="${LAUNCH_AGENTS_DIR}/com.snappr.agent.plist"

# Create LaunchAgents directory if it doesn't exist
mkdir -p "${LAUNCH_AGENTS_DIR}"

# Generate the plist file
cat > "${PLIST_PATH}" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.snappr.agent</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/bin/open</string>
        <string>${APP_BUNDLE}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
</dict>
</plist>
EOF

echo "✅ LaunchAgent plist created at: ${PLIST_PATH}"
echo ""
echo "To enable auto-start:"
echo "  launchctl load ${PLIST_PATH}"
echo ""
echo "To disable auto-start:"
echo "  launchctl unload ${PLIST_PATH}"
echo ""
echo "To remove auto-start:"
echo "  rm ${PLIST_PATH}"
