#!/bin/bash
# AuraOS ZFS Snapshot Manager
# Create, list, restore, and clean up ZFS snapshots.
#
# Usage:
#   zfs-snapshot.sh create [dataset] [name]   # Create a named snapshot
#   zfs-snapshot.sh list [dataset]            # List snapshots
#   zfs-snapshot.sh restore <snapshot>        # Rollback to snapshot
#   zfs-snapshot.sh clean [dataset]           # Remove old snapshots
#   zfs-snapshot.sh diff <snapshot1> <snap2>  # Show changes between snapshots

set -euo pipefail

POOL_NAME="aura-pool"
DATASET="${2:-$POOL_NAME/home/aura}"

ok()   { echo "  [OK] $*"; }
fail() { echo "  [!!] $*" >&2; exit 1; }

cmd="${1:-help}"

case "$cmd" in
    create)
        NAME="${3:-manual-$(date +%Y%m%d-%H%M%S)}"
        FULL="$DATASET@$NAME"
        zfs snapshot "$FULL"
        ok "Snapshot created: $FULL"
        ;;

    list|ls)
        echo "  Snapshots for $DATASET:"
        zfs list -t snapshot -r "$DATASET" -o name,creation,used | awk '{print "    " $0}'
        ;;

    restore|rollback)
        SNAPSHOT="${3:-}"
        [ -z "$SNAPSHOT" ] && fail "Usage: $0 restore <snapshot-name>"
        FULL="$DATASET@$SNAPSHOT"
        # Verify exists
        zfs list -t snapshot "$FULL" >/dev/null 2>&1 || fail "Snapshot not found: $FULL"
        echo "  WARNING: This will rollback $DATASET to $FULL"
        echo "  All changes since the snapshot will be lost."
        read -p "  Continue? [y/N] " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            # Must unmount and remount for active datasets
            zfs rollback -r "$FULL"
            ok "Rolled back to $FULL"
        else
            echo "  Cancelled."
        fi
        ;;

    clean|prune)
        # Keep last 24 hourly, 7 daily, 4 weekly
        echo "  Pruning old snapshots for $DATASET..."

        for prefix in hourly daily weekly; do
            COUNT=$(zfs list -t snapshot -o name -r "$DATASET" | grep "@$prefix-" | wc -l)
            case "$prefix" in
                hourly) KEEP=24 ;;
                daily)  KEEP=7  ;;
                weekly) KEEP=4  ;;
            esac
            if [ "$COUNT" -gt "$KEEP" ]; then
                zfs list -t snapshot -o name -r "$DATASET" | grep "@$prefix-" | sort -r | tail -n +$((KEEP + 1)) | while read -r snap; do
                    zfs destroy "$snap" && echo "    Removed: $snap"
                done
            fi
        done
        ok "Cleanup complete"
        ;;

    diff)
        SNAP1="${3:-}"
        SNAP2="${4:-}"
        [ -z "$SNAP1" ] || [ -z "$SNAP2" ] && fail "Usage: $0 diff <snap1> <snap2>"
        echo "  Changes between $DATASET@$SNAP1 and $DATASET@$SNAP2:"
        zfs diff "$DATASET@$SNAP1" "$DATASET@$SNAP2" 2>/dev/null | head -50 || \
            fail "One or both snapshots not found"
        ;;

    help|*)
        echo "AuraOS ZFS Snapshot Manager"
        echo ""
        echo "Usage:"
        echo "  $0 create [dataset] [name]     Create snapshot"
        echo "  $0 list [dataset]              List snapshots"
        echo "  $0 restore <snapshot>          Rollback to snapshot"
        echo "  $0 clean [dataset]             Prune old snapshots"
        echo "  $0 diff <snap1> <snap2>        Show changes"
        echo ""
        echo "Default dataset: $POOL_NAME/home/aura"
        ;;
esac
