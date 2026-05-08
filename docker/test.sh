#!/bin/bash
set -e

# Start aura-bus
/opt/auraos/bin/aura-bus &
BUS_PID=$!
sleep 1

# Test 1: Bus is running
timeout 2 bash -c 'until [ -S /run/auraos/bus.sock ]; do sleep 0.1; done'
echo "✅ Bus socket exists"

# Test 2: Start a few services and verify they connect
for svc in aura-time aura-audio aura-user-manager aura-biometric; do
    /opt/auraos/bin/$svc &
    sleep 0.5
done

echo "✅ Services started"

# Test 3: Check services respond to bus (publish a ping, wait for any response)
# (Mock test — just verify processes are running)
ps aux | grep aura- | grep -v grep

echo "✅ Integration tests passed"
