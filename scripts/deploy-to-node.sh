#!/bin/bash
set -euo pipefail

# Deploy AuraOS to ThinkPad node (192.168.5.110)
# Usage: ./scripts/deploy-to-node.sh [target_host]

TARGET_HOST="${1:-aura@192.168.5.110}"
TARGET_USER="${TARGET_HOST%@*}"
TARGET_IP="${TARGET_HOST#*@}"
BINARIES_DIR="/opt/auraos/bin"
REMOTE_PROFILE="/etc/profile.d/aura-profile.sh"
LOCAL_PROFILE="docker/aura-profile.sh"
DEPLOY_TMP="/tmp/auraos-deploy"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[OK]${NC} $1"
}

warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

fail() {
    echo -e "${RED}[FAIL]${NC} $1"
    exit 1
}

# Step 1: Build auraos:latest image
echo "🔨 Building auraos:latest image..."
if docker build -f docker/Dockerfile -t auraos:latest . > /dev/null 2>&1; then
    log "Docker image built successfully"
else
    fail "Failed to build Docker image"
fi

# Step 2: Extract binaries from image
echo "📦 Extracting binaries from Docker image..."
rm -rf "$DEPLOY_TMP"
mkdir -p "$DEPLOY_TMP"

CONTAINER_ID=$(docker create auraos:latest)
if docker cp "${CONTAINER_ID}:${BINARIES_DIR}/" "$DEPLOY_TMP/" > /dev/null 2>&1; then
    log "Binaries extracted from container: $CONTAINER_ID"
else
    fail "Failed to extract binaries from container"
fi

docker rm -f "$CONTAINER_ID" > /dev/null 2>&1
log "Container removed"

# Step 3: rsync binaries to target
echo "📡 Syncing binaries to $TARGET_HOST..."
if rsync -av --checksum --delete "$DEPLOY_TMP/" "${TARGET_HOST}:${BINARIES_DIR}/"; then
    log "Binaries synced successfully"
else
    fail "Failed to sync binaries"
fi

# Step 4: rsync aura-profile.sh
echo "📡 Syncing aura-profile.sh..."
if rsync -av --checksum "$LOCAL_PROFILE" "${TARGET_HOST}:${REMOTE_PROFILE}"; then
    log "aura-profile.sh synced successfully"
else
    warn "Failed to sync aura-profile.sh (non-critical)"
fi

# Step 5: Restart services on target
echo "🔄 Restarting services on $TARGET_HOST..."
if ssh "${TARGET_HOST}" "sudo systemctl restart aura-init 2>/dev/null" 2>/dev/null; then
    log "Services restarted via systemctl"
else
    warn "systemctl failed, using fallback method..."
    if ssh "${TARGET_HOST}" "sudo pkill aura-init 2>/dev/null; sleep 1; sudo /opt/auraos/bin/aura-init &"; then
        log "Services restarted via fallback (pkill + manual start)"
    else
        fail "Failed to restart services"
    fi
fi

# Step 6: Health checks
echo "🏥 Running health checks..."
HEALTH_OK=true

# Check aura-bus socket exists
if ssh "${TARGET_HOST}" "test -S /var/run/aura-bus/aura-bus.sock && echo 'OK'"; then
    log "✅ aura-bus socket exists"
else
    warn "❌ aura-bus socket not found"
    HEALTH_OK=false
fi

# Check aura-fabric-hub is listening on port 51900
if ssh "${TARGET_HOST}" "ss -tlnp | grep -q ':51900' && echo 'OK'"; then
    log "✅ aura-fabric-hub listening on port 51900"
else
    warn "❌ aura-fabric-hub not listening on port 51900"
    HEALTH_OK=false
fi

# Check key binaries exist on target
echo "📋 Verifying binaries on target..."
for binary in aura-init aura-fabric-daemon aura-fabric-hub aura-companion aura-session aura-install aura-network aura-setup aura-presence aura-bus aura-vfs; do
    if ssh "${TARGET_HOST}" "test -x ${BINARIES_DIR}/${binary}"; then
        log "✅ ${binary}"
    else
        warn "❌ ${binary} missing or not executable"
        HEALTH_OK=false
    fi
done

# Step 7: Summary
echo ""
echo "=========================================="
echo "🚀 DEPLOYMENT SUMMARY"
echo "=========================================="
echo "Target:     ${TARGET_HOST}"
echo "Binaries:   ${BINARIES_DIR}"
echo "Profile:    ${REMOTE_PROFILE}"
echo "Status:     $([ "$HEALTH_OK" = true ] && echo -e "${GREEN}SUCCESS${NC}" || echo -e "${YELLOW}PARTIAL${NC}")"
echo "=========================================="

if [ "$HEALTH_OK" = true ]; then
    echo "✅ All health checks passed!"
    exit 0
else
    echo "⚠️  Some health checks failed. Please investigate."
    exit 0
fi
