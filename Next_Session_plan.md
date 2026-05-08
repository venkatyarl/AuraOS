# AuraOS — Next Session Plan

> **Consolidated:** 2026-05-03
> **Supersedes:** `ROADMAP.md`, `PHASES.md`, `PHASES_4-9_PLAN.md`, `PHASES_10-14_PLAN.md`, `PRODUCT_STRATEGY.md`, `ARCHITECTURE.md`, `COMPETITIVE_ANALYSIS.md`, `DIRECTORY_PLAN.md`, `PHILOSOPHY.md`, `APPS_ECOSYSTEM_DESIGN.md`, `AUDIT_REPORT.md`, `docs/PHASES.md`, `.forgefleet/context.md`, `.claude/plans/forgefleet-roadmap.md`
> **Status:** Build clean ✅ | Tests passing (84) ✅ | 3,228 files staged for commit

---

## 1. Product Strategy

### The Pivot: "Aura Ubuntu"
- **Stop building a kernel.** Ship an AI-native Linux experience on Ubuntu first.
- **Replace the kernel last.** The moat is the companion + DEFS, not ring-0 memory management.
- **Three phases:**
  1. **Aura Experience on Linux** (Months 1–6): Ubuntu base + Aura services preinstalled. Target: 1,000 active users, 10 PRs.
  2. **AuraOS as a Distro** (Months 6–18): `aura-init` replaces systemd, DEFS as primary filesystem, full local LLM. Target: 10,000 users, first enterprise pilot.
  3. **Bare Metal** (Years 2–4): Replace Linux kernel for specific hardware (ARM first). Target: first OEM partnership.

### What We Keep
| Feature | Why |
|---------|-----|
| Aura companion | The product. The interface. The reason we exist. |
| DEFS semantic layer | The moat. Semantic metadata on proven storage (OpenZFS). |
| Aura shell | The experience. Glass-morphism from the mockup. |
| Intent router | Differentiator. Voice/text → OS action pipeline. |
| Session/presence manager | Security model. Biometric, passwordless. |
| Fabric mesh | Future revenue. Distributed compute between devices. |

### What We Cut (Permanently)
| Feature | Reason |
|---------|--------|
| 1,085 empty kernel modules | Technical debt. Archived. |
| Crucible language | No user asked for this. Revisit in 2028. |
| Self-evolving OS (git PRs) | Cool demo, zero safety. Revisit after AGI. |
| Full driver stack (GPU, NIC, etc.) | Linux handles this for 10+ years. |
| Enterprise mesh (GDPR, FedRAMP) | Sell to enterprises after we have 10k users. |
| Smart home / Car / IoT | Massive scope creep. Partner or plugin. |
| Relationship manager (200+ modules) | Feature, not OS. App-layer. |

### One-Sentence Strategy
> **AuraOS is not an operating system. It is the AI-native experience layer that makes any computer feel like a secretary.**

---

## 2. Roadmap (Quarterly)

### Q2 2026 — "Clean Slate"
- [x] Archive 1,085 empty kernel stubs + 2,052 unused modules
- [x] Fix kernel `main.rs` header + compile
- [x] Fix workspace tests (TTS + SDK doctest)
- [ ] Reorganize `kernel/src/` into ring directories (follow `DIRECTORY_PLAN.md`)
- [ ] Delete/fix remaining corrupted AI-generated files in kernel/src
- [ ] CI/CD: GitHub Actions — build kernel + workspace on every PR
- [ ] Docker dev env polish — `docker compose up` gives working AuraOS dev environment

**Demo:** 30-second video of kernel booting in QEMU, drawing logo, responding to keyboard.

### Q3 2026 — "Companion Alpha"
- [ ] Ubuntu installer script: `curl https://auraos.dev/install | bash`
- [ ] Companion daemon as systemd user service
- [ ] Local LLM support (llama.cpp / ollama default)
- [ ] Voice input (Whisper): wake word → transcribe → intent → action
- [ ] TTS output (espeak-ng or Piper)
- [ ] Intent → action pipeline: "Open my calendar" opens calendar app
- [ ] OpenZFS integration with semantic metadata layer
- [ ] Basic shell UI (Electron or Tauri with glass-morphism mockup)

**Demo:** 2-minute video of user saying "Hey Aura, what's on my calendar today?" → OS speaks back → opens calendar app.

### Q4 2026 — "Developer Preview"
- [ ] Aura SDK v0.1 (`#[aura_ui]`, `#[aura_service]`, `#[aura_data]` proc macros)
- [ ] App bundle format finalized (`.aura` with manifest, WASM, DEFS data)
- [ ] App marketplace (CLI): `aura-install com.example.myapp`
- [ ] 5 demo apps: Terminal, Files, Settings, Notes, Calculator
- [ ] Developer docs site: docs.auraos.dev
- [ ] DEFS query API — search particles by semantic tags
- [ ] Cross-device sync v1 — phone companion app syncs presence + notifications

**Demo:** Livestream: build a "Hello Aura" app in 10 minutes, bundle it, install it.

### Q1 2027 — "Public Beta"
- [ ] Bootable AuraOS ISO installer (Ubuntu base + Aura layer)
- [ ] OTA delta updates for OS components
- [ ] Local-first LLM by default; cloud LLM is opt-in with clear cost labels
- [ ] Privacy dashboard — user sees exactly what companion knows
- [ ] Community forum (Discourse or Matrix)
- [ ] Bug bounty program ($500–$5,000 for critical security)
- [ ] First enterprise conversation — pitch to 3 companies for pilot

**Success Metric:** 1,000 MAU. 100 apps in marketplace. $0 revenue (expected).

### Q2–Q3 2027 — "v1.0 Release"
- [ ] App marketplace monetization (15% cut on paid apps)
- [ ] Aura Cloud (optional): encrypted sync + backup subscription ($5/mo)
- [ ] Hardware certification program: "AuraOS Ready" laptops
- [ ] Enterprise agent platform: per-agent-hour pricing
- [ ] Kernel replacement begins (init → scheduler → memory manager)
- [ ] DEFS native driver (kernel module instead of FUSE)

**Success Metric:** 10,000 MAU. $50K MRR. 5 enterprise pilots.

### Beyond 2027 — "The Long Game"
- [ ] ARM-based AuraOS devices (dedicated AI appliance)
- [ ] Crucible language (intent-based programming for non-developers)
- [ ] Self-evolution v1 (OS suggests fixes, human approves PRs)
- [ ] Hardware partnerships ("AuraOS Inside" licensing)

### Anti-Roadmap (What We Will NOT Do)
| Quarter | Rejected Item | Why |
|---------|--------------|-----|
| Q2 2026 | Write more stub modules | 1,085 archived. No more. |
| Q3 2026 | Build our own GPU driver | Linux + Mesa works. |
| Q4 2026 | Smart home hub | Partner with Home Assistant. |
| Q1 2027 | Car integration | Android Auto / CarPlay compat only. |
| Q2 2027 | Full kernel replacement | Not until 50K+ users. |
| 2028+ | Self-modifying OS | Safety research required. |

---

## 3. Build Phases (Completed + Next)

### Completed Phases 1–13

| Phase | Status | What Was Built |
|-------|--------|----------------|
| 1 | ✅ | Ambient desktop shell (wgpu + winit, shader background, command bar, companion orb) |
| 2 | ✅ | Text rendering (fontdue atlas + wgpu text quads, keyboard input, command bar typing) |
| 3 | ✅ | Shell↔Companion Bus (Unix socket pub/sub, state sync, session launcher) |
| 4 | ✅ | Surface management (app registry, lifecycle, launcher grid, glassmorphic cards, SDF shapes) |
| 5 | ✅ | ThinkPad deployment (deploy script, GDM auto-login, systemd units, model sync) |
| 6 | ✅ | Voice pipeline (whisper.cpp, AudioCapture + VAD, wake word, voice→intent→action→TTS) |
| 7 | ✅ | Storage layer (ZFS pool + datasets, snapshots, auto-snapshot cron, migration) |
| 8 | ✅ | Demo & polish (warning cleanup, Docker optimization, integration tests, deploy script) |
| 9 | ✅ | Init system (`aura-init` supervisor, `aura-initctl`, 6 boot phases, bus integration, graceful shutdown) |
| 10 | ✅ | Device management (19 services replacing Ubuntu userland — power, audio, display, BT, USB, network, notifications, clipboard, idle, settings, update, session, bundle manager, fabric hub) |
| 11 | ✅ | LLM system (`aura-llm` crate, `aura-llm-server`, hardware auto-detection, model registry, companion fleet router) |
| 12 | ✅ | LLM-controllable OS (bus-native ActionExecutor, 12+ domains, 30+ intents, fast path vs LLM path, system tools) |
| 13 | ✅ | Wayland compositor MVP (Smithay-based, headless + nested backends, wl_compositor, xdg_shell, wl_seat, wl_output, wl_shm) |

### Progress: ~53% AuraOS
```
Kernel     █░░░░░░░░░░░  5% × 15% =  0.8pp
Services   ███████████░ 95% × 25% = 23.8pp
Display    ████████░░░░ 75% × 25% = 18.8pp
Apps       ████░░░░░░░░ 35% × 20% =  7.0pp
Infra      ██░░░░░░░░░░ 20% × 15% =  3.0pp
                                    ─────
                                    53.4%
```

### Next Phases

| Phase | Feature | Est. LOC | Est. Time |
|-------|---------|----------|-----------|
| 14 | XWayland + App Bundles (Firefox, Terminal real functionality) | ~2,500 | 3 days |
| 15 | Deep Network Stack (DNS resolver, DHCP client, firewall) | ~2,000 | 2-3 days |
| 16 | Kernel Integration (custom kernel modules, boot chain) | ~2,500 | 3 days |
| 17 | App Store & Delta Updates | ~2,000 | 2-3 days |
| 18 | Code Signing & Notarization | ~1,500 | 2 days |
| 19 | Hardware Abstraction Layer | ~2,500 | 3 days |
| 20 | Live Migration / Snapshot | ~2,000 | 2-3 days |
| 21 | Neural Inference Engine | ~1,500 | 2 days |
| 22 | Distributed Consensus | ~2,000 | 2-3 days |
| 23 | Kernel Hardening | ~1,500 | 2 days |
| 24 | Final Integration & QA | ~1,000 | 2 days |
| **Audit fixes** | All P0-P2 items | ~3,000 | 3-4 days |
| **Total** | | **~17,000** | **~3-4 weeks** |

> Assumes 4-6 hours/day, parallel agent builds.

---

## 4. Architecture

### Three Products, One Language
- **AuraOS** = the operating system. Manages hardware, runs apps, AI-native experience.
- **DEFS** = the file format/filesystem. Stores data as Particles with Dimensions in Manifolds. Used by AuraOS natively.
- **VyMatik** = the database server. Separate product. Thin on AuraOS+DEFS, full on other OSes.

### Ring Architecture (7 Rings)

| Ring | Name | Contents |
|------|------|----------|
| 0 | `foundation/` | boot, arch (x86_64, aarch64, riscv), hal, process, ipc, power |
| 1 | `io/` | drivers (block, net, gpu, input, audio, display, sensor, biometric, iot), media |
| 2 | `defs/` | particle_io, dimension_io, gravity_io, manifold_io, entropy_io, density_io, quantum_io, membrane_io, journal, snapshot, dedup, encrypt, vfs, compat, backup |
| 3 | `trust/` | crypto, auth, policy, ai_defense |
| 4 | `cortex/` | engine, perception, cognition, memory, learning, safety |
| 5 | `agent/` | orchestrator, skills (ASF, MCP, A2A), automation, compose, mesh |
| 6 | `experience/` | desktop, shell, rendering, voice_ui, widgets, notifications, accessibility, i18n, apps, marketplace |
| 7 | `world/` | enterprise, family, home, vehicle, social, commerce |

- `aether/` — Communication protocol (protocol, transport, bridge)
- `services/` — Cross-cutting (observe, config, sync, runtime, update, migration)

### Design Principles
- DEFS is a filesystem (like ext4/NTFS), not a database
- AuraOS reads DEFS natively; VyMatik adds network server on top
- No queries — intent-based data access via cortex
- No folders — Realms emerge from data relationships
- No traditional backups — quantum log + entropy layers + continuous replication
- Each ring depends only on rings below it

---

## 5. Competitive Moat

### What NO ONE Has
1. **DEFS** — No filesystem understands its own content
2. **Agent Process Model** — No OS has native agent processes with memory
3. **Trust Zones** — No OS has 4-tier data isolation with hardware backing
4. **Kernel Orchestrator** — No OS has Mission Control in the kernel
5. **Self-Evolution** — No OS creates PRs to fix itself
6. **Crucible** — No intent-based programming language exists
7. **Secretary Model** — No OS has mandatory share notifications
8. **Tool Registry** — No OS auto-discovers CLI capabilities for NLP

### Revenue Models
| Model | Description |
|-------|-------------|
| OS License | $99 personal, $299 enterprise/seat/year |
| Marketplace Cut | 15-30% of WASM/Crucible app sales |
| DEFS License | Open spec, commercial implementations licensed per-node |
| Enterprise Agent Platform | Per-agent-hour pricing |
| Hardware Partnerships | "AuraOS Inside" OEM licensing |

### Recommended Strategy
1. Open-source the kernel (build community)
2. Monetize DEFS enterprise license
3. Monetize the app marketplace
4. Enterprise agent platform as SaaS
5. Patent licensing (21 Suvayar patents)

---

## 6. App Ecosystem Design

### AuraOS App Bundle Format (`.aura`)
```
MyApp.aura/
  aura.toml          # Manifest — name, version, capabilities, bus topics
  bin/               # Executable(s)
  lib/               # Shared libraries
  resources/         # Icons, themes, sounds, fonts
  schema/            # JSON schemas for bus messages
  docs/              # User-facing documentation
  signature          # Ed25519 signature of the bundle
```

### Why Better Than Apple
| Apple's Approach | AuraOS Approach |
|-----------------|-----------------|
| Opaque `.app` bundle | Transparent `.aura` directory, human-readable manifest |
| Code signing controlled by Apple | Ed25519 verification, user-controlled trust |
| App Store gatekeeping | Mesh P2P distribution + optional curated hubs |
| Coarse sandboxing via entitlements | Fine-grained capability-based sandboxing |
| Apps are black boxes | Apps expose internal state via bus — fully inspectable |
| Limited inter-app communication | Bus-native semantic events |
| Static installation | Atomic CRDT-backed updates, no "save" needed |
| Privacy policy is a PDF | Capabilities are code — what app can do is explicit |

### New Packaging Crate: `crates/aura-pack`
- `AuraHeader` — 256-byte fixed header with magic `AURA`
- `PackOptions` / `UnpackOptions` — compression (zstd 1-22), signature verification
- `DeltaPatch` — file-level diff (Copy/Replace/Add/Delete)
- `AuraReceipt` — tracks every file for clean uninstall
- `AssetCatalog` — dark mode variants (`@dark`, `@light`, `@hc`)
- `BundleSigner` — Ed25519 signing + verification

---

## 7. Security Hardening (Completed)

| Layer | What Was Done |
|-------|---------------|
| Scribe | AES-256-GCM encryption + Argon2id key derivation |
| Capability tokens | Ed25519 signing (forgery-resistant) |
| Bundle exec | SHA-256 verification + path canonicalization |
| Sandbox | seccomp-bpf filter (19 syscalls blocked) |
| Bus socket | `0o660` permissions + `SO_PEERCRED` + 1 MiB payload limit |

### Audit Results (2026-05-03)
- **Build:** 0 compiler warnings, 0 errors
- **Tests:** 84 tests passing (up from 22)
- **Service definitions:** 45 `service.toml` files completed
- **Active Rust LOC:** ~47,046 across 256 files
- **Workspace members:** 63 crates

### Known macOS-Only Compile Failures (Excluded from workspace)
| Crate | Issue | Status on Linux/Docker |
|-------|-------|------------------------|
| `kernel` | x86-interrupt ABI not supported on macOS | ✅ Builds with `cargo +nightly --target x86_64-aura.json` |
| `shell/wayland-compositor` | smithay 0.7 incompatible with winit 0.30 + calloop 0.14 | ✅ Builds fine with compatible versions |

---

## 8. ForgeFleet Parallel Track

> ForgeFleet is related infrastructure (15 nodes, Taylor leader). Not AuraOS-specific but shares the companion/fleet stack.

### Remaining Work: ~12-14 weeks parallel to production-ready

#### P0 — Infrastructure (~3 weeks parallel)
- Postgres HA (primary + hot standby + auto-failover)
- Redis resilience (primary+replica via Sentinel)
- NATS JetStream (durable streams for audit/cost/alerts/tasks)
- Structured observability (OTel, Prometheus, Grafana, Loki)
- Alerting system (policies + webhooks + escalation)
- Secrets encryption (`age` + rotation)
- Production bugfixes (Ace build_beat timeouts, openclaw FD leaks, port binding)

#### P1 — Intelligence (~3 weeks parallel)
- Orchestration LLM (replace keyword matcher with `qwen3.5-9b` planner)
- Inter-Node RPC (`POST /v1/internal/delegate`)
- Load-Aware Task Claiming (capacity-based, not FIFO)
- Adaptive Router (circuit breakers, priority queues, fallback chain)
- Context Engine completion (vault chunks + tool descriptions + session memory)
- Async Job Queue (`?async=true` → ticket + poll/webhook)

#### P2 — Experience & Operations (~5 weeks parallel)
- Dashboard v2 (agent service map, session Gantt, GPU heatmap, task Kanban)
- TUI v2 (fleet topology ASCII, live queue, GPU sparklines)
- Virtual Brain tail (Telegram routing, AOF + Lua, vault index)
- Automated Review Pipeline (`pending_review` auto-inserted)
- Project Management completion (GitHub webhooks, `ff pm`/`ff project` CLIs)
- Self-Heal Coordination (60s loop, canary rollout, trust scores)
- Testing Pipeline (T1 fast checks, T2 LLM-as-judge, T3 safety scan)
- OpenClaw integration tail (7 providers, aliases, verification)

#### P3 — Long-Term Differentiators (~3 weeks parallel)
- Episodic memory (session index + end-of-day summary)
- Self-improvement loops (training data scorer, auto-retrain, knowledge decay)
- Dynamic Model Loading (vLLM sleep/wake, queue-depth triggers)
- Progressive Distillation (1M → 1B → 7B orchestrator)
- A2A Protocol (`ra2a` crate, agent cards, SSE streaming)
- Off-LAN (`aura` daemon, SQLite mirror, Tailscale)
- Computer Use expansion (headless Chromium, wake-word, voice stream)
- Terminology rename (`node` → `member`/`computer`, ~4,927 occurrences)

---

## 9. Key Concepts Reference

### DEFS (Data-Enriched File System)
- Separate repo: `github.com/taylor-oclaw/DEFS`
- Files understand themselves (semantic tags, content hashing, dedup)
- 13 Suvayar patents
- Dual backronym: "Data-Enriched" (standalone) / "Dimensional Encoding" (VyMatik)

### VyMatik Concepts (in AuraOS/DEFS)
- **Resonance:** intelligent data encoding on disk
- **Singularity:** natural data clustering (replaces folders)
- **Gravity:** semantic relationships between all data
- **Density:** intelligent caching based on access patterns
- **Entropy:** version layers, data decay
- **Manifolds:** per-user data worlds
- **Membranes:** sharing contracts
- **NullSpace:** unauthorized data is nonexistent
- **Quantum logging:** every access is an audit entry

### Philosophy
- **The OS IS an agent, and it runs agents.**
- Not "an OS with AI features bolted on." AI is the fundamental organizing principle.
- Three interaction modes: Voice, Command Bar, Gesture/Touch
- Developers get NLP-to-command bridge + raw terminal mode
- Secretary Model Permissions: OS sees everything (it's your secretary), but sharing requires approval, third-party agents get zero access by default, NO ROOT
- Trust Zones: Personal Core (never leaves device) → Contextual → Collaborative → Public
- Git-Based Self-Evolution: OS detects issues → analyzes → writes fix → tests → creates PR → human approval → merged → all devices get fix

---

## 10. How to Use This Plan

1. **Every task must tie to a demo checkpoint.** If you can't demo it, don't build it.
2. **Scope cuts require PM approval.** The default answer to new features is "no."
3. **Weekly build reviews.** If it doesn't compile, nothing else matters.
4. **Monthly metric reviews.** Are we hitting user targets? If not, cut more scope.
5. **Delete, don't decorate.** Empty files are not progress. Celebrate deletion.
6. **Build on Linux.** macOS is for development only; test in Docker or on ThinkPad.

---

*Last updated: 2026-05-03*
*Owner: Product Manager + Engineering Lead*
*Next review: 2026-06-03 or after first alpha release, whichever comes first*
