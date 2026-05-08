# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM rust:1.82-bookworm AS builder
WORKDIR /auraos

# Build deps: pkg-config for linking, ALSA for cpal audio capture
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libasound2-dev libxkbcommon-dev \
    libgbm-dev libdrm-dev libegl1-mesa-dev \
    libudev-dev libinput-dev libseat-dev \
    && rm -rf /var/lib/apt/lists/*

# Cache dependencies first (copy manifests, build empty lib, then copy src)
COPY Cargo.toml Cargo.lock ./
COPY kernel/Cargo.toml         kernel/Cargo.toml
COPY boot/Cargo.toml           boot/Cargo.toml
COPY crates/aura-manifest/Cargo.toml   crates/aura-manifest/Cargo.toml
COPY crates/aura-sdk/Cargo.toml        crates/aura-sdk/Cargo.toml
COPY crates/aura-fabric/Cargo.toml     crates/aura-fabric/Cargo.toml
COPY crates/aura-bundle/Cargo.toml     crates/aura-bundle/Cargo.toml
COPY crates/aura-bus/Cargo.toml        crates/aura-bus/Cargo.toml
COPY services/init/Cargo.toml          services/init/Cargo.toml
COPY services/action-runtime/Cargo.toml services/action-runtime/Cargo.toml
COPY services/network/Cargo.toml       services/network/Cargo.toml
COPY services/session-manager/Cargo.toml services/session-manager/Cargo.toml
COPY services/vfs/Cargo.toml           services/vfs/Cargo.toml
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
COPY shell/aura-shell/Cargo.toml       shell/aura-shell/Cargo.toml
COPY shell/wayland-compositor/Cargo.toml shell/wayland-compositor/Cargo.toml
COPY shell/aura-sh/Cargo.toml           shell/aura-sh/Cargo.toml
COPY services/context/Cargo.toml       services/context/Cargo.toml
COPY services/semantic-fs/Cargo.toml   services/semantic-fs/Cargo.toml
COPY services/mesh/Cargo.toml          services/mesh/Cargo.toml
COPY services/adaptive/Cargo.toml      services/adaptive/Cargo.toml
COPY services/scribe/Cargo.toml        services/scribe/Cargo.toml
COPY services/caps/Cargo.toml          services/caps/Cargo.toml
COPY services/memory-v2/Cargo.toml     services/memory-v2/Cargo.toml
COPY services/sandbox/Cargo.toml       services/sandbox/Cargo.toml
COPY services/computer-use/Cargo.toml  services/computer-use/Cargo.toml
COPY services/voice/Cargo.toml         services/voice/Cargo.toml
COPY services/healer/Cargo.toml        services/healer/Cargo.toml
COPY crates/aura-crdt/Cargo.toml       crates/aura-crdt/Cargo.toml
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
    -p aura-action-runtime \
    -p aura-apps-files \
    -p aura-apps-settings \
    -p aura-apps-terminal \
    -p aura-fabric \
    -p aura-companion \
    -p aura-session-manager \
    -p aura-bundle \
    -p aura-network-service \
    -p aura-network-drivers \
    -p aura-manifest \
    -p aura-services-setup-wizard \
    -p aura-presence \
    -p aura-power \
    -p aura-audio \
    -p aura-time \
    -p aura-notifications \
    -p aura-bluetooth \
    -p aura-usb \
    -p aura-clipboard \
    -p aura-display \
    -p aura-display-driver \
    -p aura-network-config \
    -p aura-settings-store \
    -p aura-idle \
    -p aura-update \
    -p aura-bundle-manager \
    -p aura-llm-server \
    -p aura-bus \
    -p aura-intents \
    -p aura-memory \
    -p aura-services-vfs \
    -p aura-shell \
    -p aura-sh \
    -p aura-wayland-compositor \
    -p aura-user-manager \
    -p aura-biometric \
    -p aura-audio-intelligence \
    -p aura-phone-bridge \
    -p aura-vision \
    -p aura-camera \
    -p aura-microphone \
    -p aura-companion-llm \
    -p aura-companion-whisper \
    -p aura-companion-tts \
    -p aura-context \
    -p aura-semantic-fs \
    -p aura-mesh \
    -p aura-adaptive \
    -p aura-scribe \
    -p aura-caps \
    -p aura-memory-v2 \
    -p aura-sandbox \
    -p aura-computer-use \
    -p aura-crdt \
    -p aura-voice \
    -p aura-healer \
    -p aura-pack \
    2>&1 && \
    ls target/release/aura-network || (echo "ERROR: aura-network binary not found" && exit 1)

# ── Stage 1b: whisper.cpp build ───────────────────────────────────────────────
FROM ubuntu:24.04 AS whisper-builder
RUN apt-get update && apt-get install -y --no-install-recommends \
    git cmake build-essential ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /whisper
RUN git clone --depth 1 https://github.com/ggerganov/whisper.cpp.git . && \
    cmake -B build -DWHISPER_BUILD_EXAMPLES=ON -DBUILD_SHARED_LIBS=OFF && \
    cmake --build build --config Release -j$(nproc)

# Download model
RUN mkdir -p /opt/auraos/models && \
    curl -L -o /opt/auraos/models/ggml-tiny.en.bin \
    https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-tiny.en.bin

# ── Stage 1c: llama.cpp build ─────────────────────────────────────────────────
FROM ubuntu:24.04 AS llama-builder
RUN apt-get update && apt-get install -y --no-install-recommends \
    git cmake build-essential ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /llama
RUN git clone --depth 1 https://github.com/ggerganov/llama.cpp.git . && \
    cmake -B build \
        -DLLAMA_BUILD_EXAMPLES=ON \
        -DLLAMA_BUILD_SERVER=ON \
        -DBUILD_SHARED_LIBS=OFF \
        -DLLAMA_NATIVE=OFF \
        -DLLAMA_AVX2=ON \
        -DLLAMA_AVX=ON \
        -DLLAMA_FMA=ON \
        -DLLAMA_F16C=ON && \
    cmake --build build --config Release -j$(nproc) --target llama-server

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM ubuntu:24.04 AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    # espeak for TTS
    espeak-ng \
    # ALSA/PulseAudio for microphone capture (cpal)
    libasound2t64 \
    libgomp1 \
    pulseaudio-utils \
    # getent for DNS
    libnss-resolve \
    # procps for health checks
    procps \
    # python3 for integration test protocol scripts
    python3 \
    # curl for integration tests
    curl \
    netcat-openbsd \
    # xvfb for shell testing in Docker
    xvfb \
    libxcursor1 \
    libxrandr2 \
    libxi6 \
    libxkbcommon-x11-0 \
    libxkbcommon0 \
    mesa-utils \
    mesa-vulkan-drivers \
    libvulkan1 \
    fonts-dejavu-core \
    # xwayland for X11 app compatibility
    xwayland \
    && rm -rf /var/lib/apt/lists/*

# Create AuraOS directory structure
RUN mkdir -p \
    /opt/auraos/bin \
    /opt/auraos/bundles \
    /opt/auraos/hub-bundles \
    /opt/auraos/settings \
    /opt/auraos/models \
    /var/lib/auraos/sessions \
    /run/auraos \
    /var/log/auraos \
    /tmp/.X11-unix && \
    chmod 777 /run/auraos && \
    chmod 1777 /tmp/.X11-unix

# Create aura user
RUN useradd -m -s /bin/bash -u 1001 aura && \
    chown -R aura:aura /opt/auraos /var/lib/auraos

# Create user runtime dir (XDG_RUNTIME_DIR)
RUN mkdir -p /run/user/1001 && \
    chmod 700 /run/user/1001 && \
    chown aura:aura /run/user/1001

# Copy binaries from builder
COPY --from=builder /auraos/target/release/aura-init            /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-initctl         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-action-runtime  /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-fabric-daemon   /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-fabric-hub    /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-companion     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-session       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-install       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-network       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-network-driver /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-setup         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-presence      /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-power         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-audio         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-time          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-notifications /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-bluetooth     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-usb           /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-clipboard     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-display       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-display-driver /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-network-config /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-settings-store /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-idle           /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-update         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-bundle-manager /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-llm-server     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-vfs           /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-bus           /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-files          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-settings       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-terminal       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-shell          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-sh              /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-compositor     /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-user-manager    /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-biometric       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-audio-intelligence /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-phone-bridge    /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-vision          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-camera          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-intents         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-memory          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-microphone      /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-llm             /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-whisper         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-tts             /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-context          /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-semantic-fs      /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-mesh             /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-adaptive         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-scribe            /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-caps              /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-memory-v2         /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-sandbox           /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-computer-use       /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-voice              /opt/auraos/bin/
COPY --from=builder /auraos/target/release/aura-healer             /opt/auraos/bin/

# Copy service definitions
COPY services/init/services/ /opt/auraos/services/
COPY services/audio/service.toml /opt/auraos/services/aura-audio.toml
COPY services/time/service.toml /opt/auraos/services/aura-time.toml
COPY services/notifications/service.toml /opt/auraos/services/aura-notifications.toml
COPY services/bluetooth/service.toml /opt/auraos/services/aura-bluetooth.toml
COPY services/usb/service.toml /opt/auraos/services/aura-usb.toml
COPY services/clipboard/service.toml /opt/auraos/services/aura-clipboard.toml
COPY services/display/service.toml /opt/auraos/services/aura-display.toml
COPY drivers/display/service.toml /opt/auraos/services/aura-display-driver.toml
COPY services/network-config/service.toml /opt/auraos/services/aura-network-config.toml
COPY drivers/network/service.toml /opt/auraos/services/aura-network-driver.toml
COPY services/settings-store/service.toml /opt/auraos/services/aura-settings-store.toml
COPY services/idle/service.toml /opt/auraos/services/aura-idle.toml
COPY services/update/service.toml /opt/auraos/services/aura-update.toml
COPY services/bundle-manager/service.toml /opt/auraos/services/aura-bundle-manager.toml
COPY services/llm-server/service.toml /opt/auraos/services/aura-llm-server.toml
COPY services/action-runtime/service.toml /opt/auraos/services/aura-action-runtime.toml
COPY services/audio-intelligence/service.toml /opt/auraos/services/aura-audio-intelligence.toml
COPY services/biometric/service.toml /opt/auraos/services/aura-biometric.toml
COPY services/network/service.toml /opt/auraos/services/aura-network.toml
COPY services/phone-bridge/service.toml /opt/auraos/services/aura-phone-bridge.toml
COPY services/power/service.toml /opt/auraos/services/aura-power.toml
COPY services/presence/service.toml /opt/auraos/services/aura-presence.toml
COPY services/session-manager/service.toml /opt/auraos/services/aura-session-manager.toml
COPY services/setup-wizard/service.toml /opt/auraos/services/aura-setup-wizard.toml
COPY services/user-manager/service.toml /opt/auraos/services/aura-user-manager.toml
COPY services/vfs/service.toml /opt/auraos/services/aura-vfs.toml
COPY services/vision/service.toml /opt/auraos/services/aura-vision.toml
COPY drivers/camera/service.toml /opt/auraos/services/aura-camera.toml
COPY companion/intents/service.toml /opt/auraos/services/aura-intents.toml
COPY companion/memory/service.toml /opt/auraos/services/aura-memory.toml
COPY drivers/microphone/service.toml /opt/auraos/services/aura-microphone.toml
COPY companion/llm/service.toml /opt/auraos/services/aura-llm.toml
COPY companion/whisper/service.toml /opt/auraos/services/aura-whisper.toml
COPY companion/tts/service.toml /opt/auraos/services/aura-tts.toml
COPY services/context/service.toml /opt/auraos/services/aura-context.toml
COPY services/semantic-fs/service.toml /opt/auraos/services/aura-semantic-fs.toml
COPY services/mesh/service.toml /opt/auraos/services/aura-mesh.toml
COPY services/adaptive/service.toml /opt/auraos/services/aura-adaptive.toml
COPY services/scribe/service.toml /opt/auraos/services/aura-scribe.toml
COPY services/caps/service.toml /opt/auraos/services/aura-caps.toml
COPY services/memory-v2/service.toml /opt/auraos/services/aura-memory-v2.toml
COPY services/sandbox/service.toml /opt/auraos/services/aura-sandbox.toml
COPY services/computer-use/service.toml /opt/auraos/services/aura-computer-use.toml
COPY services/voice/service.toml /opt/auraos/services/aura-voice.toml
COPY services/healer/service.toml /opt/auraos/services/aura-healer.toml

# Copy whisper.cpp binary and model
COPY --from=whisper-builder /whisper/build/bin/whisper-cli      /opt/auraos/bin/
COPY --from=whisper-builder /opt/auraos/models/ggml-tiny.en.bin /opt/auraos/models/
RUN chmod +x /opt/auraos/bin/whisper-cli

# Copy llama.cpp server binary
COPY --from=llama-builder /llama/build/bin/llama-server         /opt/auraos/bin/
RUN chmod +x /opt/auraos/bin/llama-server

# Session files
COPY scripts/sessions/aura-session /opt/auraos/bin/
COPY scripts/sessions/auraos.desktop /usr/share/xsessions/
RUN chmod +x /opt/auraos/bin/aura-session

# Add binaries to PATH
ENV PATH="/opt/auraos/bin:$PATH"
ENV RUST_LOG=info

USER aura
WORKDIR /home/aura

# Default: run the hub server (overridable via docker-compose)
EXPOSE 51900
CMD ["/opt/auraos/bin/aura-fabric-hub", "--hub-name", "docker-test"]
