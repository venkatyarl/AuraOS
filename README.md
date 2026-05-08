# AuraOS

> The Ambient Intelligence Operating System

AuraOS is an AI-native computing experience. It is not "an OS with AI features bolted on" — it is an OS where AI is the fundamental organizing principle.

## Status: Pre-Alpha

AuraOS is in active early development. The kernel boots on x86_64 bare metal with framebuffer, keyboard, and mouse support. The userland services (init, session management, AI companion, semantic filesystem) compile and run on Linux.

**Current focus:** Ship the Aura experience as a Linux desktop layer while the bare-metal kernel matures.

## Quick Start

### Build the Kernel
```bash
cd kernel
cargo +nightly build --target x86_64-unknown-none
```

### Build Boot Images
```bash
cd boot
KERNEL_BIN=../target/x86_64-unknown-none/debug/aura-kernel cargo run
# Outputs: aura-os-uefi.img, aura-os-bios.img
```

### Run Userland Services
```bash
# Build everything except the kernel
cargo build --workspace --exclude aura-kernel

# Run the AI companion
cargo run -p aura-companion

```

### Run in Docker
```bash
docker compose up
```

## Architecture

- **`kernel/`** — Bare-metal x86_64 kernel (no_std Rust)
- **`boot/`** — BIOS/UEFI disk image builder
- **`services/`** — Init, session manager, VFS, network, presence, etc.
- **`companion/`** — AI companion daemon with LLM routing, intent resolution, memory
- **`shell/`** — Compositor, input, surfaces, themes (design phase)
- **`apps/`** — Terminal, Files, Settings (stubs)
- **`crates/`** — SDK, bus, manifest, fabric, bundle
- **`drivers/`** — Camera, display, microphone, network drivers (stubs)
- **`mobile/`** — iOS/Android companion apps (stubs)

## Philosophy

- **The OS IS an agent, and it runs agents.**
- **No shell — the OS IS the interface.** Voice, command bar, gesture.
- **Secretary model permissions.** The OS sees everything but shares nothing without approval.
- **DEFS filesystem.** Files understand themselves — semantic tags, relationships, trust zones.
- **Local-first AI.** Cloud is opt-in. Your data stays on your device.

## Product Strategy

See [`PRODUCT_STRATEGY.md`](PRODUCT_STRATEGY.md) for the honest assessment and pivot to "Aura on Linux first."

See [`ROADMAP.md`](ROADMAP.md) for the realistic, phased delivery plan.

## Contributing

We are not accepting drive-by PRs for new kernel modules. If you want to contribute:

1. Pick an item from [`ROADMAP.md`](ROADMAP.md) Q2 2026
2. Join the community (Discord/Matrix — coming soon)
3. Fix a bug or improve a test

## License

MIT — See [LICENSE](LICENSE)

## Author

Created by [Venkat Yarlagadda](https://github.com/taylor-oclaw)
