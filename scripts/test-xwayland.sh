#!/bin/bash
# XWayland integration test for AuraOS Wayland Compositor
# Verifies that X11 apps can run inside the AuraOS compositor

set -e

export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/1001}"
mkdir -p "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"

# Clean up stale sockets
rm -f "$XDG_RUNTIME_DIR/aura-wayland.sock" "$XDG_RUNTIME_DIR/aura-wayland.sock.lock"

# Ensure X11 socket dir exists
mkdir -p /tmp/.X11-unix
chmod 1777 /tmp/.X11-unix

echo "=== Starting AuraOS Compositor (headless) ==="
RUST_LOG=info aura-compositor --headless > /tmp/compositor.log 2>&1 &
COMPOSITOR_PID=$!

# Wait for compositor to be ready
for i in {1..30}; do
    if grep -q "X11 WM started" /tmp/compositor.log 2>/dev/null; then
        break
    fi
    sleep 0.2
done

echo "=== Checking XWayland status ==="
if ! pgrep -f "Xwayland" >/dev/null; then
    echo "FAIL: XWayland did not spawn"
    cat /tmp/compositor.log
    kill $COMPOSITOR_PID 2>/dev/null || true
    exit 1
fi

echo "=== Checking DISPLAY socket ==="
if [ ! -S "/tmp/.X11-unix/X0" ]; then
    echo "FAIL: X11 socket not found"
    kill $COMPOSITOR_PID 2>/dev/null || true
    exit 1
fi

echo "=== Querying X11 display ==="
if command -v xdpyinfo >/dev/null 2>&1; then
    xdpyinfo -display :0 | head -5
else
    echo "SKIP: xdpyinfo not installed"
fi

echo "=== Launching xclock (X11 app) ==="
if command -v xclock >/dev/null 2>&1; then
    timeout 2 xclock -display :0 >/dev/null 2>&1 || true
    
    if grep -q "New X11 window" /tmp/compositor.log; then
        echo "PASS: xclock created an X11 window"
    else
        echo "FAIL: xclock did not create an X11 window"
        cat /tmp/compositor.log
        kill $COMPOSITOR_PID 2>/dev/null || true
        exit 1
    fi
else
    echo "SKIP: xclock not installed"
fi

echo "=== Compositor log summary ==="
grep -E "Output|XWayland|X11 window|xwayland" /tmp/compositor.log | head -15

echo ""
echo "=== All XWayland tests passed ==="
kill $COMPOSITOR_PID 2>/dev/null || true
