#!/bin/bash
# Deploy AuraOS to the Aura node (ThinkPad at 192.168.5.110)
# Builds a Docker image locally, extracts the Linux binaries, rsyncs them.
#
# Usage:
#   ./scripts/deploy-to-aura.sh                  # deploy to default node
#   AURA_HOST=192.168.5.111 ./scripts/deploy-to-aura.sh

set -uo pipefail

AURA_HOST="${AURA_HOST:-192.168.5.110}"
AURA_USER="${AURA_USER:-aura}"
AURA_SSH="${AURA_USER}@${AURA_HOST}"
BIN_DIR="/opt/auraos/bin"
EXTRACT_DIR="$(mktemp -d)/auraos-deploy"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(dirname "$SCRIPT_DIR")"

BINARIES=(
    aura-init
    aura-initctl
    aura-action-runtime
    aura-bus
    aura-fabric-hub
    aura-fabric-daemon
    aura-companion
    aura-session
    aura-install
    aura-network
    aura-power
    aura-setup
    aura-presence
    aura-shell
    aura-files
    aura-settings
    aura-terminal
)

ok()   { echo "  [OK] $*"; }
fail() { echo "  [!!] $*" >&2; }
step() { echo; echo "── $* ──────────────────────────────────────────"; }

echo ""
echo "  ╔══════════════════════════════════════════╗"
echo "  ║      AuraOS Deploy → ${AURA_HOST}         "
echo "  ╚══════════════════════════════════════════╝"
echo ""

# ── 1. Build Docker image ─────────────────────────────────────────────────────
step "1/6  Building Docker image"
cd "$REPO_ROOT"
if docker build -f docker/Dockerfile -t auraos:latest . 2>&1 | tail -3; then
    ok "auraos:latest built"
else
    fail "Docker build failed"
    exit 1
fi

# ── 2. Extract binaries ───────────────────────────────────────────────────────
step "2/6  Extracting binaries and models from image"
mkdir -p "$EXTRACT_DIR" "$EXTRACT_DIR-models"
CONTAINER_ID=$(docker create auraos:latest)
docker cp "${CONTAINER_ID}:/opt/auraos/bin/." "$EXTRACT_DIR/"
docker cp "${CONTAINER_ID}:/opt/auraos/models/." "$EXTRACT_DIR-models/" 2>/dev/null || true
docker rm "$CONTAINER_ID" > /dev/null
ok "Extracted to $EXTRACT_DIR"
ls -lh "$EXTRACT_DIR"/ | awk '{print "       " $5 "  " $9}' | grep -v '^$'

# ── 3. Rsync binaries to node ─────────────────────────────────────────────────
step "3/6  Syncing binaries to ${AURA_SSH}:${BIN_DIR}"
ssh "$AURA_SSH" "sudo mkdir -p $BIN_DIR && sudo chown ${AURA_USER}:${AURA_USER} $BIN_DIR"

rsync -av --checksum --progress \
    "$EXTRACT_DIR"/ \
    "${AURA_SSH}:${BIN_DIR}/" 2>&1 | grep -E "^(sending|aura-|Number of)" | head -20

ok "Binaries synced"

# ── 3.5 Rsync models ──────────────────────────────────────────────────────────
if [ -n "$(ls -A "$EXTRACT_DIR-models" 2>/dev/null)" ]; then
    step "3.5/6  Syncing models to ${AURA_SSH}:/opt/auraos/models"
    ssh "$AURA_SSH" "sudo mkdir -p /opt/auraos/models && sudo chown ${AURA_USER}:${AURA_USER} /opt/auraos/models"
    rsync -av --checksum --progress \
        "$EXTRACT_DIR-models"/ \
        "${AURA_SSH}:/opt/auraos/models/" 2>&1 | grep -E "^(sending|ggml-|Number of)" | head -10
    ok "Models synced"
fi

# ── 4. Install session files ──────────────────────────────────────────────────
step "4/6  Installing desktop session"

# Install xsessions desktop file
ssh "$AURA_SSH" "sudo mkdir -p /usr/share/xsessions" << 'EOF'
cat << 'DESKTOP' | ssh "$AURA_SSH" "sudo tee /usr/share/xsessions/auraos.desktop > /dev/null"
[Desktop Entry]
Name=AuraOS
Comment=The AI-Native Operating System
Exec=/opt/auraos/bin/aura-session
Type=Application
DESKTOP
EOF

# Make session script executable
ssh "$AURA_SSH" "sudo chmod +x ${BIN_DIR}/aura-session"
ok "AuraOS session installed to /usr/share/xsessions/"

# ── 5. Configure GDM auto-login ───────────────────────────────────────────────
step "5/6  Configuring GDM auto-login"

ssh "$AURA_SSH" "sudo tee /etc/gdm3/custom.conf > /dev/null" << GDM
# GDM configuration for AuraOS auto-login
[daemon]
AutomaticLoginEnable=true
AutomaticLogin=${AURA_USER}
DefaultSession=auraos

[security]

[xdmcp]

[chooser]

[debug]
GDM

# Also set the user's default session via AccountsService
ssh "$AURA_SSH" "sudo mkdir -p /var/lib/AccountsService" << 'EOF'
cat << 'AS' | ssh "$AURA_SSH" "sudo tee /var/lib/AccountsService/users/${AURA_USER} > /dev/null"
[User]
Language=en_US.UTF-8
XSession=auraos
SystemAccount=false
AS
EOF

ok "GDM auto-login configured for user '${AURA_USER}'"

# ── 6. Install/update systemd units ───────────────────────────────────────────
step "6/6  Installing systemd units"

install_unit() {
    local name="$1"
    local content="$2"
    ssh "$AURA_SSH" "sudo tee /etc/systemd/system/${name}.service > /dev/null" <<< "$content"
    echo "       ${name}.service"
}

install_unit "aura-action-runtime" "[Unit]
Description=AuraOS Action Runtime
After=network.target
Before=aura-companion.service aura-session.service

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-action-runtime
Restart=always
RestartSec=2
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-bus" "[Unit]
Description=AuraOS Inter-Service Event Bus
After=network.target aura-action-runtime.service
Before=aura-session.service aura-presence.service

[Service]
Type=simple
User=${AURA_USER}
ExecStartPre=/bin/mkdir -p /run/auraos
ExecStartPre=/bin/chmod 777 /run/auraos
ExecStart=${BIN_DIR}/aura-bus
Restart=always
RestartSec=2
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-network" "[Unit]
Description=AuraOS Network Service
After=network.target

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-network
Restart=on-failure
RestartSec=10
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-session" "[Unit]
Description=AuraOS Session Manager
After=aura-bus.service

[Service]
Type=simple
User=${AURA_USER}
Environment=DISPLAY=:1
Environment=XAUTHORITY=/run/user/1000/gdm/Xauthority
ExecStart=${BIN_DIR}/aura-session
Restart=always
RestartSec=3
Environment=RUST_LOG=info

[Install]
WantedBy=graphical.target"

install_unit "aura-presence" "[Unit]
Description=AuraOS Presence Detection
After=aura-bus.service

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-presence
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-fabric-hub" "[Unit]
Description=AuraOS Fabric Hub Server
After=network.target

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-fabric-hub --hub-name aura-node
Restart=always
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-fabric-daemon" "[Unit]
Description=AuraOS Fabric Discovery Daemon
After=network.target

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-fabric-daemon --subnet 192.168.5.0/24
Restart=on-failure
RestartSec=10
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-companion" "[Unit]
Description=AuraOS AI Companion
After=aura-bus.service aura-session.service

[Service]
Type=simple
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-companion --agent
Restart=on-failure
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-setup" "[Unit]
Description=AuraOS First-Boot Setup Wizard
After=aura-session.service
ConditionPathExists=!/opt/auraos/settings/setup.done

[Service]
Type=oneshot
User=${AURA_USER}
ExecStart=${BIN_DIR}/aura-setup
RemainAfterExit=no
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

install_unit "aura-power" "[Unit]
Description=AuraOS Power Management
After=aura-bus.service

[Service]
Type=simple
User=root
ExecStart=${BIN_DIR}/aura-power
Restart=always
RestartSec=3
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target"

ssh "$AURA_SSH" "sudo systemctl daemon-reload"
ok "systemd units installed and reloaded"

# ── 7. Enable, start, health check ────────────────────────────────────────────
step "7/7  Starting services"

SERVICES=(aura-action-runtime aura-bus aura-network aura-session aura-presence aura-power aura-fabric-hub aura-fabric-daemon aura-companion)

ssh "$AURA_SSH" "sudo systemctl enable ${SERVICES[*]} 2>/dev/null; sudo systemctl restart ${SERVICES[*]} 2>&1 || true"

# Wait briefly then check
ssh "$AURA_SSH" "sleep 2 && systemctl is-active ${SERVICES[*]} 2>&1" | while IFS= read -r line; do
    echo "       $line"
done

echo ""
echo "  Health checks:"

# Bus socket
if ssh "$AURA_SSH" "test -S /run/auraos/bus.sock" 2>/dev/null; then
    ok "aura-bus socket exists (/run/auraos/bus.sock)"
else
    fail "aura-bus socket NOT found"
fi

# Fabric port
if ssh "$AURA_SSH" "nc -z localhost 51900" 2>/dev/null; then
    ok "aura-fabric-hub listening on :51900"
else
    fail "aura-fabric-hub NOT listening on :51900"
fi

# Setup wizard
if ssh "$AURA_SSH" "test -f /opt/auraos/settings/setup.done" 2>/dev/null; then
    ok "First-boot setup complete"
else
    echo "  [--] First-boot setup: will run on next start"
fi

# ── Optional ZFS setup prompt ────────────────────────────────────────────────
if ssh "$AURA_SSH" "command -v zpool >/dev/null 2>&1 && zpool list 2>/dev/null | grep -q 'no pools available'" 2>/dev/null; then
    echo ""
    echo "  [ZFS] ZFS tools installed but no pool found."
    echo "  To create ZFS storage on the ThinkPad:"
    echo "    ssh ${AURA_SSH} 'sudo /opt/auraos/bin/zfs-setup.sh /dev/sdX'"
    echo "  Or with a test file:"
    echo "    ssh ${AURA_SSH} 'sudo /opt/auraos/bin/zfs-setup.sh --file'"
fi

# Cleanup
rm -rf "$EXTRACT_DIR" "$EXTRACT_DIR-models"

echo ""
echo "  ✓ Deploy complete → ${AURA_HOST}"
echo ""
echo "  Next steps on the ThinkPad:"
echo "    1. sudo systemctl restart gdm3"
echo "    2. Or reboot: sudo reboot"
echo ""
