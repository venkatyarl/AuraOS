#!/bin/bash
# AuraOS startup script — runs inside the dev container
# Starts all services in background, then keeps SSH alive

export RUST_LOG=info
export PATH="/opt/auraos/bin:$PATH"

echo ""
echo "  AuraOS booting..."
echo ""

# ── 1. Fabric Hub (listen for device connections) ─────────────────────────────
/opt/auraos/bin/aura-fabric-hub --hub-name "docker-node" \
    > /var/log/aura-fabric-hub.log 2>&1 &
FABRIC_PID=$!
echo "  [OK] aura-fabric-hub  (PID $FABRIC_PID, port 51900)"

# ── 2. Fabric Discovery Daemon ────────────────────────────────────────────────
/opt/auraos/bin/aura-fabric-daemon --subnet 172.28.0.0/24 \
    > /var/log/aura-fabric-daemon.log 2>&1 &
echo "  [OK] aura-fabric-daemon (PID $!)"

# ── 3. Session Manager ────────────────────────────────────────────────────────
/opt/auraos/bin/aura-session \
    > /var/log/aura-session.log 2>&1 &
echo "  [OK] aura-session  (PID $!)"

# ── 4. Init Supervisor ────────────────────────────────────────────────────────
/opt/auraos/bin/aura-init \
    > /var/log/aura-init.log 2>&1 &
echo "  [OK] aura-init  (PID $!)"

echo ""
echo "  All services running. SSH ready on port 22."
echo "  Connect: ssh aura@localhost -p 2222"
echo ""

# ── 5. SSH daemon (foreground — keeps container alive) ────────────────────────
mkdir -p /var/run/sshd
exec /usr/sbin/sshd -D -e
