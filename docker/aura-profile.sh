# AuraOS shell profile — loaded for every login shell

export PATH="/opt/auraos/bin:$PATH"
export RUST_LOG=info
export AURA_NODE="docker-node"

# Handy aliases
alias aura-status='_aura_status'
alias logs='_aura_logs'

_aura_status() {
    echo ""
    echo "  AuraOS Service Status"
    echo "  ─────────────────────────────────────────"
    for svc in aura-fabric-hub aura-fabric-daemon aura-session aura-init; do
        pid=$(pgrep -f "$svc" 2>/dev/null | head -1)
        if [ -n "$pid" ]; then
            printf "  %-24s \033[0;32m● running\033[0m  (PID %s)\n" "$svc" "$pid"
        else
            printf "  %-24s \033[0;31m○ stopped\033[0m\n" "$svc"
        fi
    done
    echo ""
    echo "  Fabric hub: $(nc -z localhost 51900 2>/dev/null && echo 'listening on :51900' || echo 'not reachable')"
    echo ""
}

_aura_logs() {
    local svc="${1:-aura-fabric-hub}"
    local logfile="/var/log/${svc}.log"
    if [ -f "$logfile" ]; then
        tail -f "$logfile"
    else
        echo "No log file found for: $svc"
        echo "Available: $(ls /var/log/aura-*.log 2>/dev/null | xargs -n1 basename 2>/dev/null | sed 's/.log//')"
    fi
}

# Show a compact status line on login
echo ""
echo "  Node: $AURA_NODE  |  Type 'aura-status' to see services  |  'aura-companion' to chat"
echo ""
