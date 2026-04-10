# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM rust:1.82-bookworm AS builder
WORKDIR /auraos

# Build deps: FUSE3 for aurafs, pkg-config for linking
RUN apt-get update && apt-get install -y --no-install-recommends \
    libfuse3-dev \
    fuse3 \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies first (copy manifests, build empty lib, then copy src)
COPY Cargo.toml Cargo.lock ./
COPY kernel/Cargo.toml         kernel/Cargo.toml
COPY boot/Cargo.toml           boot/Cargo.toml
COPY crates/aura-manifest/Cargo.toml   crates/aura-manifest/Cargo.toml
COPY crates/aura-sdk/Cargo.toml        crates/aura-sdk/Cargo.toml
COPY crates/aura-fabric/Cargo.toml     crates/aura-fabric/Cargo.toml
COPY crates/aura-bundle/Cargo.toml     crates/aura-bundle/Cargo.toml
COPY services/init/Cargo.toml          services/init/Cargo.toml
COPY services/aurafs/Cargo.toml        services/aurafs/Cargo.toml
COPY services/network/Cargo.toml       services/network/Cargo.toml
COPY services/session-manager/Cargo.toml services/session-manager/Cargo.toml
COPY services/vfs/Cargo.toml           services/vfs/Cargo.toml
COPY services/audio-intelligence/Cargo.toml services/audio-intelligence/Cargo.toml
COPY services/biometric/Cargo.toml     services/biometric/Cargo.toml
COPY services/phone-bridge/Cargo.toml  services/phone-bridge/Cargo.toml
COPY services/presence/Cargo.toml      services/presence/Cargo.toml
COPY services/setup-wizard/Cargo.toml  services/setup-wizard/Cargo.toml
COPY services/vision/Cargo.toml        services/vision/Cargo.toml
COPY services/user-manager/Cargo.toml  services/user-manager/Cargo.toml
COPY shell/compositor/Cargo.toml       shell/compositor/Cargo.toml
COPY shell/surfaces/Cargo.toml         shell/surfaces/Cargo.toml
COPY shell/input/Cargo.toml            shell/input/Cargo.toml
COPY shell/themes/Cargo.toml           shell/themes/Cargo.toml
COPY drivers/camera/Cargo.toml         drivers/camera/Cargo.toml
COPY drivers/display/Cargo.toml        drivers/display/Cargo.toml
COPY drivers/microphone/Cargo.toml     drivers/microphone/Cargo.toml
COPY drivers/network/Cargo.toml        drivers/network/Cargo.toml
COPY companion/llm/Cargo.toml          companion/llm/Cargo.toml
COPY companion/whisper/Cargo.toml      companion/whisper/Cargo.toml
COPY companion/tts/Cargo.toml          companion/tts/Cargo.toml
COPY companion/intents/Cargo.toml      companion/intents/Cargo.toml
COPY companion/memory/Cargo.toml       companion/memory/Cargo.toml
COPY companion/daemon/Cargo.toml       companion/daemon/Cargo.toml
COPY apps/terminal/Cargo.toml          apps/terminal/Cargo.toml
COPY apps/files/Cargo.toml             apps/files/Cargo.toml
COPY apps/settings/Cargo.toml          apps/settings/Cargo.toml

# Copy all source
COPY . .

# Build only the userspace services (skip bare-metal kernel, boot, and GPU shell)
RUN cargo build --release \
    -p aura-services-init \
    -p aura-services-aurafs \
    -p aura-fabric \
    -p aura-companion \
    -p aura-session-manager \
    -p aura-bundle \
    -p aura-network-service \
    -p aura-manifest \
    2>&1

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM ubuntu:24.04 AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    # FUSE for aurafs
    fuse3 \
    libfuse3-3 \
    # espeak for TTS
    espeak-ng \
    # getent for DNS
    libnss-resolve \
    # procps for health checks
    procps \
    # python3 for integration test protocol scripts
    python3 \
    # curl for integration tests
    curl \
    netcat-openbsd \
    && rm -rf /var/lib/apt/lists/*

# Create AuraOS directory structure
RUN mkdir -p \
    /opt/auraos/bin \
    /opt/auraos/bundles \
    /opt/auraos/hub-bundles \
    /opt/auraos/settings \
    /opt/auraos/models \
    /var/lib/auraos/sessions \
    /var/lib/aurafs \
    /aurafs

# Create aura user
RUN useradd -m -s /bin/bash -u 1001 aura && \
    chown -R aura:aura /opt/auraos /var/lib/auraos /aurafs

# Copy binaries from builder
COPY --from=builder /auraos/target/release/aura-init          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aurafs             /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-fabric-daemon /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-fabric-hub    /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-companion     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-session       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-install       /opt/auraos/bin/

# Add binaries to PATH
ENV PATH="/opt/auraos/bin:$PATH"
ENV RUST_LOG=info

USER aura
WORKDIR /home/aura

# Default: run the hub server (overridable via docker-compose)
EXPOSE 51900
CMD ["/opt/auraos/bin/aura-fabric-hub", "--hub-name", "docker-test"]
