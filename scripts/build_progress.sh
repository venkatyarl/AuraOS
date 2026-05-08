#!/bin/bash
# Live progress bar for AuraOS multi-phase build

JSON_FILE=".build_progress.json"

show_bar() {
    local pct=$1
    local width=40
    local filled=$((pct * width / 100))
    local empty=$((width - filled))
    printf "\r["
    printf "%${filled}s" | tr ' ' '█'
    printf "%${empty}s" | tr ' ' '░'
    printf "] %3d%%" "$pct"
}

while true; do
    if [ -f "$JSON_FILE" ]; then
        clear
        echo "╔══════════════════════════════════════════════════════════════╗"
        echo "║         AURAOS MULTI-PHASE BUILD — LIVE PROGRESS            ║"
        echo "╠══════════════════════════════════════════════════════════════╣"
        
        # Parse and display each phase
        for phase in 4-agentic 5-context 6-semantic 9-init; do
            status=$(python3 -c "import json; d=json.load(open('$JSON_FILE')); print(d['phases']['$phase']['status'])" 2>/dev/null || echo "unknown")
            progress=$(python3 -c "import json; d=json.load(open('$JSON_FILE')); print(d['phases']['$phase']['progress'])" 2>/dev/null || echo "0")
            agent=$(python3 -c "import json; d=json.load(open('$JSON_FILE')); print(d['phases']['$phase']['agent'])" 2>/dev/null || echo "?")
            
            icon="⏳"
            [ "$status" = "building" ] && icon="🔨"
            [ "$status" = "done" ] && icon="✅"
            [ "$status" = "failed" ] && icon="❌"
            
            printf "║ Phase %-10s %s %3s%%  %-20s ║\n" "$phase" "$icon" "$progress" "$status"
        done
        
        overall=$(python3 -c "import json; d=json.load(open('$JSON_FILE')); print(d.get('overall', 0))" 2>/dev/null || echo "0")
        echo "╠══════════════════════════════════════════════════════════════╣"
        printf "║ OVERALL: "
        show_bar "$overall"
        printf "   ║\n"
        echo "╚══════════════════════════════════════════════════════════════╝"
    fi
    sleep 2
done
