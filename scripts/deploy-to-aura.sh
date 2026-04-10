#!/bin/bash
# Deploy AuraOS components to the Aura node (ThinkPad W541)
# Usage: ./scripts/deploy-to-aura.sh [--host 192.168.5.110] [--user aura]

set -e

AURA_HOST="${AURA_HOST:-192.168.5.110}"
AURA_USER="${AURA_USER:-aura}"
AURA_SSH="${AURA_USER}@${AURA_HOST}"
DEPLOY_DIR="/opt/auraos/deploy"
BIN_DIR="/opt/auraos/bin"

echo "======================================"
echo " AuraOS Deploy → Aura Node"
echo " Host: $AURA_HOST"
echo "======================================"

# ── 1. Build on Aura node (native Linux x86_64) ──────────────────────────────
echo "[1/4] Building on Aura node..."
ssh "$AURA_SSH" "cd ~/taylorProjects/AuraOS && cargo build --release \
    -p aura-services-init \
    -p aura-services-aurafs \
    -p aura-fabric \
    -p aura-companion \
    2>&1 | tail -20"

# ── 2. Install binaries ───────────────────────────────────────────────────────
echo "[2/4] Installing binaries..."
ssh "$AURA_SSH" "sudo mkdir -p $BIN_DIR && sudo chown aura:aura $BIN_DIR"

ssh "$AURA_SSH" "cp ~/taylorProjects/AuraOS/target/release/aura-init $BIN_DIR/"
ssh "$AURA_SSH" "cp ~/taylorProjects/AuraOS/target/release/aurafs $BIN_DIR/ 2>/dev/null || echo 'aurafs: build on Linux only'"
ssh "$AURA_SSH" "cp ~/taylorProjects/AuraOS/target/release/aura-fabric-daemon $BIN_DIR/ 2>/dev/null || true"
ssh "$AURA_SSH" "cp ~/taylorProjects/AuraOS/target/release/aura-fabric-hub $BIN_DIR/ 2>/dev/null || true"
ssh "$AURA_SSH" "cp ~/taylorProjects/AuraOS/target/release/aura-companion $BIN_DIR/ 2>/dev/null || true"

# ── 3. Install systemd service units (Phase 1 Ubuntu mode) ───────────────────
echo "[3/4] Installing systemd service units..."

ssh "$AURA_SSH" "sudo tee /etc/systemd/system/aurafs.service > /dev/null" << 'UNIT_EOF'
[Unit]
Description=AuraOS DEFS Filesystem
After=network.target
Before=aura-init.service

[Service]
Type=simple
User=aura
ExecStartPre=/bin/mkdir -p /aurafs /var/lib/aurafs
ExecStart=/opt/auraos/bin/aurafs /aurafs --store /var/lib/aurafs
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
UNIT_EOF

ssh "$AURA_SSH" "sudo tee /etc/systemd/system/aura-fabric.service > /dev/null" << 'UNIT_EOF'
[Unit]
Description=AuraOS Fabric Hub Daemon
After=network.target aurafs.service

[Service]
Type=simple
User=aura
ExecStart=/opt/auraos/bin/aura-fabric-daemon --subnet 192.168.5.0/24
Restart=on-failure
RestartSec=10
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
UNIT_EOF

ssh "$AURA_SSH" "sudo tee /etc/systemd/system/aura-fabric-hub.service > /dev/null" << 'UNIT_EOF'
[Unit]
Description=AuraOS Fabric Hub Server
After=network.target

[Service]
Type=simple
User=aura
ExecStart=/opt/auraos/bin/aura-fabric-hub --hub-name aura
Restart=always
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
UNIT_EOF

ssh "$AURA_SSH" "sudo tee /etc/systemd/system/aura-companion.service > /dev/null" << 'UNIT_EOF'
[Unit]
Description=AuraOS AI Companion
After=network.target aura-fabric.service

[Service]
Type=simple
User=aura
ExecStart=/opt/auraos/bin/aura-companion --user aura
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
UNIT_EOF

ssh "$AURA_SSH" "sudo tee /etc/systemd/system/aura-init.service > /dev/null" << 'UNIT_EOF'
[Unit]
Description=AuraOS Service Manager
After=network.target aurafs.service aura-fabric.service

[Service]
Type=simple
User=root
ExecStart=/opt/auraos/bin/aura-init
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
UNIT_EOF

ssh "$AURA_SSH" "sudo systemctl daemon-reload"

# ── 4. Create /aurafs mount point and start services ─────────────────────────
echo "[4/4] Starting AuraOS services..."
ssh "$AURA_SSH" "sudo mkdir -p /aurafs && sudo chown aura:aura /aurafs"
ssh "$AURA_SSH" "sudo systemctl enable aurafs aura-fabric aura-fabric-hub aura-companion aura-init"
ssh "$AURA_SSH" "sudo systemctl start aurafs || true"
ssh "$AURA_SSH" "sudo systemctl start aura-fabric || true"
ssh "$AURA_SSH" "sudo systemctl start aura-fabric-hub || true"
ssh "$AURA_SSH" "sudo systemctl start aura-companion || true"
ssh "$AURA_SSH" "sudo systemctl start aura-init || true"

echo ""
echo "======================================"
echo " Deploy complete!"
echo ""
ssh "$AURA_SSH" "systemctl status aurafs aura-fabric aura-init --no-pager 2>&1 | grep -E '(Active|Loaded|●)' | head -10"
echo "======================================"
