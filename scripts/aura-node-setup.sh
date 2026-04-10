#!/bin/bash
# AuraOS ThinkPad W541 - Post-Install Setup Script
# Run this on the ThinkPad immediately after Ubuntu 24.04 LTS is installed.
# Usage: bash thinkpad-setup.sh

set -e

AURAOS_USER="${USER}"
AURAOS_DIR="/opt/auraos"
DEPLOY_DIR="/opt/auraos/deploy"
LOG="/var/log/auraos-setup.log"

echo "======================================"
echo " AuraOS Node Setup — ThinkPad W541"
echo "======================================"
echo "User: $AURAOS_USER"
echo "Log:  $LOG"
echo ""

# ── 1. System update ─────────────────────────────────────────────────────────
echo "[1/8] Updating system packages..."
sudo apt-get update -y >> "$LOG" 2>&1
sudo apt-get upgrade -y >> "$LOG" 2>&1

# ── 2. Core dependencies ──────────────────────────────────────────────────────
echo "[2/8] Installing core dependencies..."
sudo apt-get install -y \
    build-essential \
    curl \
    git \
    openssh-server \
    fuse3 \
    libfuse3-dev \
    pkg-config \
    net-tools \
    htop \
    rsync \
    jq \
    unzip \
    nasm \
    grub-pc-bin \
    xorriso \
    mtools \
    qemu-system-x86 \
    >> "$LOG" 2>&1

# ── 3. SSH server ─────────────────────────────────────────────────────────────
echo "[3/8] Configuring SSH server..."
sudo systemctl enable ssh
sudo systemctl start ssh

# ── 4. ForgeFleet SSH key ─────────────────────────────────────────────────────
echo "[4/8] Installing ForgeFleet SSH key..."
mkdir -p ~/.ssh
chmod 700 ~/.ssh

# Taylor (main machine) public key — allows ForgeFleet to connect
FORGE_KEY="ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKT7Hj7f2Htw8gqCoyfpZx2HlyBaNg3DNzsbX0zMBrV1 taylor.oclaw@mac-mini"

if ! grep -qF "$FORGE_KEY" ~/.ssh/authorized_keys 2>/dev/null; then
    echo "$FORGE_KEY" >> ~/.ssh/authorized_keys
    echo "  SSH key added."
else
    echo "  SSH key already present."
fi
chmod 600 ~/.ssh/authorized_keys

# ── 5. Rust toolchain ─────────────────────────────────────────────────────────
echo "[5/8] Installing Rust toolchain..."
if ! command -v rustup &>/dev/null; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain nightly >> "$LOG" 2>&1
    source "$HOME/.cargo/env"
else
    echo "  Rust already installed: $(rustc --version)"
fi

# Add nightly + required targets for AuraOS kernel
source "$HOME/.cargo/env"
rustup toolchain install nightly >> "$LOG" 2>&1
rustup default nightly >> "$LOG" 2>&1
rustup component add rust-src llvm-tools-preview >> "$LOG" 2>&1
rustup target add x86_64-unknown-none >> "$LOG" 2>&1

# ── 6. AuraOS directory structure ─────────────────────────────────────────────
echo "[6/8] Creating AuraOS deployment directories..."
sudo mkdir -p "$AURAOS_DIR"/{deploy,builds,logs,config,fuse}
sudo chown -R "$AURAOS_USER":"$AURAOS_USER" "$AURAOS_DIR"

# ── 7. Deploy receiver script ─────────────────────────────────────────────────
echo "[7/8] Installing deploy receiver..."
cat > "$AURAOS_DIR/receive-deploy.sh" << 'DEPLOY_EOF'
#!/bin/bash
# Called by ForgeFleet after pushing a new AuraOS build
# Usage: receive-deploy.sh <component> <build_path>
set -e

COMPONENT="${1:-unknown}"
BUILD_PATH="${2:-/opt/auraos/deploy}"
LOG="/opt/auraos/logs/deploy.log"
TIMESTAMP=$(date '+%Y-%m-%d %H:%M:%S')

echo "[$TIMESTAMP] Deploying: $COMPONENT" | tee -a "$LOG"

case "$COMPONENT" in
    "compositor"|"shell")
        echo "  → Installing AuraOS shell compositor..."
        # TODO: replace GNOME session with AuraOS compositor
        ;;
    "defs-fuse")
        echo "  → Mounting DEFS filesystem via FUSE..."
        # TODO: mount DEFS at /aurafs
        ;;
    "agent-daemon")
        echo "  → Starting AuraOS agent daemon..."
        # TODO: systemd service install
        ;;
    "kernel")
        echo "  → Installing AuraOS kernel build..."
        cp "$BUILD_PATH"/*.iso /opt/auraos/builds/ 2>/dev/null || true
        ;;
    *)
        echo "  → Generic deploy: syncing $BUILD_PATH to $AURAOS_DIR/deploy/$COMPONENT"
        rsync -a "$BUILD_PATH/" "$AURAOS_DIR/deploy/$COMPONENT/"
        ;;
esac

echo "[$TIMESTAMP] Deploy complete: $COMPONENT" | tee -a "$LOG"
DEPLOY_EOF

chmod +x "$AURAOS_DIR/receive-deploy.sh"

# ── 8. Report node info ───────────────────────────────────────────────────────
echo "[8/8] Node info:"
echo ""
echo "  Hostname : $(hostname)"
echo "  IP (eth) : $(ip addr show | grep 'inet ' | grep -v '127.0.0.1' | awk '{print $2}' | cut -d/ -f1 | head -1)"
echo "  User     : $AURAOS_USER"
echo "  Rust     : $(source $HOME/.cargo/env && rustc --version)"
echo "  FUSE     : $(fusermount3 --version 2>&1 | head -1)"
echo ""
echo "======================================"
echo " Setup complete! Give Venkat:"
echo "  - The IP address above"
echo "  - Username: $AURAOS_USER"
echo "======================================"
