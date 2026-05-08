#!/bin/bash
# AuraOS startup script — runs inside the dev container
# aura-init is PID 1-equivalent: it starts and supervises all services.
# We just launch init and then drop into sshd to keep the container alive.

export RUST_LOG=info
export PATH="/opt/auraos/bin:$PATH"

echo ""
echo "  AuraOS booting..."
echo ""

# ── 1. Init Supervisor (manages all services) ─────────────────────────────────
# aura-init starts fabric-hub, fabric-daemon, network, session — no duplication
/opt/auraos/bin/aura-init > /var/log/aura-init.log 2>&1 &
INIT_PID=$!
echo "  [OK] aura-init  (PID $INIT_PID) — supervising all services"

# Give init a moment to bring up the fabric hub before sshd grabs the terminal
sleep 1

echo ""
echo "  All services starting. SSH ready on port 22."
echo "  Connect: ssh aura@localhost -p 2222"
echo "  Logs:    /var/log/aura-init.log"
echo ""

# ── 2. SSH daemon (foreground — keeps container alive) ────────────────────────
mkdir -p /var/run/sshd
exec /usr/sbin/sshd -D -e
