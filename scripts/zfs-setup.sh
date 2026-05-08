#!/bin/bash
# AuraOS ZFS Storage Setup
# Creates the ZFS pool and datasets for the ThinkPad.
#
# Usage:
#   sudo ./scripts/zfs-setup.sh /dev/sdX    # Use a real disk
#   sudo ./scripts/zfs-setup.sh --file      # Use a sparse file (testing only)
#
# ZFS datasets:
#   aura-pool/home        - User home directories
#   aura-pool/home/aura   - Primary user
#   aura-pool/sessions    - Session hibernation snapshots
#   aura-pool/voice       - Voice recordings and transcriptions
#   aura-pool/apps        - Application data
#   aura-pool/backups     - Automatic system backups
#   aura-pool/system      - OS-level state

set -euo pipefail

POOL_NAME="aura-pool"
MOUNT_BASE="/aura"
DISK="${1:-}"

ok()   { echo "  [OK] $*"; }
fail() { echo "  [!!] $*" >&2; exit 1; }
step() { echo; echo "── $* ──────────────────────────────────────────"; }

echo ""
echo "  ╔══════════════════════════════════════════╗"
echo "  ║      AuraOS ZFS Storage Setup            ║"
echo "  ╚══════════════════════════════════════════╝"
echo ""

# ── 1. Prerequisites ──────────────────────────────────────────────────────────
step "1/6  Checking prerequisites"

if [ "$(id -u)" -ne 0 ]; then
    fail "Must run as root (sudo)"
fi

if ! command -v zpool >/dev/null 2>&1; then
    echo "  Installing ZFS utilities..."
    apt-get update -qq
    apt-get install -y -qq zfsutils-linux
fi

if modinfo zfs >/dev/null 2>&1; then
    modprobe zfs || true
    ok "ZFS kernel module available"
else
    fail "ZFS kernel module not found. Install openzfs-dkms and reboot."
fi

# ── 2. Determine target disk ──────────────────────────────────────────────────
step "2/6  Determining target storage"

if [ "$DISK" = "--file" ] || [ "$DISK" = "-f" ]; then
    # Testing mode: create a sparse file as a virtual disk
    FILE_DISK="/var/lib/auraos/zfs-disk.img"
    mkdir -p "$(dirname "$FILE_DISK")"
    if [ ! -f "$FILE_DISK" ]; then
        echo "  Creating 10GB sparse file at $FILE_DISK"
        truncate -s 10G "$FILE_DISK"
    fi
    DISK="$FILE_DISK"
    ok "Using sparse file: $DISK"
elif [ -z "$DISK" ]; then
    echo "  Available disks:"
    lsblk -dpno NAME,SIZE,MODEL | grep -E "^/dev/" | while read -r line; do
        echo "       $line"
    done
    echo ""
    echo "  Usage: $0 /dev/sdX"
    echo "         $0 --file   (for testing)"
    exit 1
elif [ ! -b "$DISK" ]; then
    fail "Not a block device: $DISK"
else
    ok "Using block device: $DISK"
fi

# Warn if pool already exists
if zpool list "$POOL_NAME" >/dev/null 2>&1; then
    echo "  WARNING: Pool '$POOL_NAME' already exists."
    read -p "  Destroy and recreate? [y/N] " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        zpool destroy "$POOL_NAME" || true
    else
        echo "  Aborted."
        exit 0
    fi
fi

# ── 3. Create ZFS pool ────────────────────────────────────────────────────────
step "3/6  Creating ZFS pool: $POOL_NAME"

# For single-disk: no redundancy. For production, use mirror.
zpool create -f \
    -o ashift=12 \
    -O compression=lz4 \
    -O atime=off \
    -O mountpoint=none \
    "$POOL_NAME" \
    "$DISK"

ok "Pool created: $POOL_NAME"
zpool list "$POOL_NAME"

# ── 4. Create datasets ────────────────────────────────────────────────────────
step "4/6  Creating ZFS datasets"

zfs create -o mountpoint="$MOUNT_BASE" "$POOL_NAME"

# User homes
zfs create -o mountpoint="$MOUNT_BASE/home" "$POOL_NAME/home"
zfs create "$POOL_NAME/home/aura"
zfs set quota=50G "$POOL_NAME/home/aura"

# System state
zfs create -o mountpoint="$MOUNT_BASE/system" "$POOL_NAME/system"

# Sessions (hibernation)
zfs create -o mountpoint="$MOUNT_BASE/sessions" "$POOL_NAME/sessions"

# Voice data
zfs create -o mountpoint="$MOUNT_BASE/voice" "$POOL_NAME/voice"

# App data
zfs create -o mountpoint="$MOUNT_BASE/apps" "$POOL_NAME/apps"

# Backups with compression and longer retention
zfs create -o mountpoint="$MOUNT_BASE/backups" "$POOL_NAME/backups"
zfs set compression=gzip-9 "$POOL_NAME/backups"

ok "Datasets created:"
zfs list -r "$POOL_NAME" | awk '{print "       " $0}'

# ── 5. Permissions ────────────────────────────────────────────────────────────
step "5/6  Setting permissions"

# Create aura user if not exists
if ! id -u aura >/dev/null 2>&1; then
    useradd -m -s /bin/bash -u 1001 aura
    ok "Created user: aura"
else
    ok "User exists: aura"
fi

# Set ownership
chown -R aura:aura "$MOUNT_BASE/home/aura"
chmod 700 "$MOUNT_BASE/home/aura"

# Symlink from traditional home
if [ -d /home/aura ] && [ ! -L /home/aura ]; then
    # Backup existing home
    mv /home/aura /home/aura.orig.$(date +%s)
    ln -s "$MOUNT_BASE/home/aura" /home/aura
    ok "Home directory linked to ZFS"
fi

# ── 6. Snapshots & cron ───────────────────────────────────────────────────────
step "6/6  Configuring snapshots"

# Enable auto-snapshot via cron
CRON_FILE="/etc/cron.d/auraos-zfs"
cat > "$CRON_FILE" << 'CRON'
# AuraOS ZFS automatic snapshots
# Hourly: keep 24
# Daily: keep 7
# Weekly: keep 4

0 * * * * root /usr/sbin/zfs snapshot aura-pool/home/aura@hourly-$(date +\%Y\%m\%d-\%H\%M) && /usr/sbin/zfs list -t snapshot -o name -r aura-pool/home/aura | grep '@hourly-' | sort -r | tail -n +25 | xargs -r /usr/sbin/zfs destroy
0 3 * * * root /usr/sbin/zfs snapshot aura-pool/home/aura@daily-$(date +\%Y\%m\%d) && /usr/sbin/zfs list -t snapshot -o name -r aura-pool/home/aura | grep '@daily-' | sort -r | tail -n +8 | xargs -r /usr/sbin/zfs destroy
0 3 * * 0 root /usr/sbin/zfs snapshot aura-pool/home/aura@weekly-$(date +\%Y\%m\%d) && /usr/sbin/zfs list -t snapshot -o name -r aura-pool/home/aura | grep '@weekly-' | sort -r | tail -n +5 | xargs -r /usr/sbin/zfs destroy
CRON

chmod 644 "$CRON_FILE"
ok "Auto-snapshot cron installed"

# Initial snapshot
zfs snapshot "$POOL_NAME/home/aura@initial-setup"
ok "Initial snapshot created"

# ── Summary ───────────────────────────────────────────────────────────────────
echo ""
echo "  ✓ ZFS storage ready"
echo ""
echo "  Pool:     $POOL_NAME"
echo "  Mount:    $MOUNT_BASE"
echo "  Disk:     $DISK"
echo ""
echo "  Datasets:"
zfs list -r "$POOL_NAME" | awk '{print "    " $0}'
echo ""
echo "  Snapshots:"
zfs list -t snapshot -r "$POOL_NAME" | awk '{print "    " $0}'
echo ""
