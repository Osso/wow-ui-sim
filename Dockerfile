# wow-ui-sim Dockerfile
#
# Build: docker build -t ghcr.io/osso/wow-ui-sim .
# Usage: docker run --rm -v ./MyAddon:/app/Interface/AddOns/MyAddon ghcr.io/osso/wow-ui-sim run-tests MyAddon

# =============================================================================
# Build Stage
# =============================================================================
ARG WOW_UI_SIM_PROFILE=retail
FROM rust:1.92-bookworm AS builder
ARG WOW_UI_SIM_PROFILE

# Install system build dependencies:
# - git: needed by some build scripts
# - pkg-config + cmake: required by C-backed Rust crates (mlua vendored Lua, wgpu)
RUN apt-get update && apt-get install -y --no-install-recommends \
    clang \
    mold \
    git \
    pkg-config \
    cmake \
    libicu-dev \
    libudev-dev \
    fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Copy dependency manifests first so Docker can cache the dep-fetch layer.
# iced-wgpu-patched/ and iced-winit-patched/ are [patch.crates-io] overrides and must be present
# before `cargo fetch` or any build step.
COPY Cargo.toml Cargo.lock ./
# Published binaries use the portable CI config, never local target-cpu=native.
COPY .cargo/config.ci.toml .cargo/config.toml
COPY iced-wgpu-patched/ iced-wgpu-patched/
COPY iced-winit-patched/ iced-winit-patched/
COPY iced-dynamic/ iced-dynamic/
COPY xtask/ xtask/
# Cargo resolves all workspace/path dependencies even for binary-only builds.
# Keep every local crate in the cached fetch layer as the workspace grows.
COPY crates/ crates/

# Cargo validates explicitly declared targets before fetching dependencies.
# Derive empty sources from the manifest so adding targets cannot stale a list.
COPY scripts/docker-stub-cargo-targets.sh /tmp/docker-stub-cargo-targets.sh
RUN sh /tmp/docker-stub-cargo-targets.sh /build/Cargo.toml && cargo fetch --locked

# License texts of all crates; an unknown license stops the image build.
COPY about.toml about.hbs ./
COPY scripts/third-party-licenses.sh /tmp/third-party-licenses.sh
RUN sh /tmp/third-party-licenses.sh /THIRD-PARTY-LICENSES.txt

# Copy the full source tree and build the simulator binary.
# Enable the retail profile and GUI rendering without sound.
COPY build.rs ./
# Retail selects retail-12-1-5, including the native ICU build/runtime dependency.
COPY build/ build/
COPY native/ native/
COPY data/ data/
# Overwrite every binary stub with real sources. Test/example/bench stubs are
# manifest-only inputs: the binary-only build below never compiles them.
COPY src/ src/
# Retail Blizzard UI comes from the pinned CDN build (data/blizzard-ui-builds/retail.json);
# the sync writes the exact provenance the runtime requires, so the image starts offline.
RUN mkdir -p /spell-bundle /cli-bundle /rarity-bundle /blizzard-ui-bundle \
    && case "$WOW_UI_SIM_PROFILE" in \
        retail) cargo build --release --bin wow-sim --bin wow-cli --no-default-features --features client-retail,gui,tools --locked \
            && mkdir -p /rarity-bundle/retail \
            && /build/target/release/wow-cli casc sync-dungeon-score-rarity --output /rarity-bundle/retail/rarity.json \
            && /build/target/release/wow-cli casc sync-blizzard-ui \
            && cp -a /root/.cache/wow-ui-sim/blizzard-ui/retail/AddOns/. /blizzard-ui-bundle/ ;; \
        wowforever) cargo build --release --bin wow-sim --bin wow-cli --no-default-features --features client-wowforever,gui,tools --locked \
            && /build/target/release/wow-cli casc sync-forever-spells --source cdn --output /spell-bundle/spells.json \
            && cp /build/target/release/wow-cli /cli-bundle/wow-cli ;; \
        *) echo "Unsupported profile: $WOW_UI_SIM_PROFILE" >&2; exit 1 ;; \
    esac \
    && strip /build/target/release/wow-sim \
    && mkdir /icu-runtime \
    && cp -L /usr/lib/x86_64-linux-gnu/libicui18n.so.72 \
             /usr/lib/x86_64-linux-gnu/libicuuc.so.72 \
             /usr/lib/x86_64-linux-gnu/libicudata.so.72 /icu-runtime/

# =============================================================================
# BlizzardUI Stage — Forever sparse-checkout from Gethe/wow-ui-source
# (Retail is synced from the pinned CDN build in the builder stage.)
# =============================================================================
FROM alpine/git AS blizzard-ui
ARG WOW_UI_SIM_PROFILE

# Never publish a cache whose tree differs from the selected profile manifest.
COPY data/blizzard-ui-files/wowforever.txt /tmp/manifests/
COPY data/blizzard-ui-builds/wowforever.json /tmp/wowforever.json
# jq is build-only here: it decodes the Forever pin JSON after the Retail exit.
RUN mkdir -p /wow-ui-source/Interface/AddOns \
    && if [ "$WOW_UI_SIM_PROFILE" = retail ]; then exit 0; fi \
    && if [ "$WOW_UI_SIM_PROFILE" != wowforever ]; then echo "Unsupported profile: $WOW_UI_SIM_PROFILE" >&2; exit 1; fi \
    && apk add --no-cache jq \
    && version="$(jq -er '.version' /tmp/wowforever.json)" \
    && revision="$(jq -er '.gethe_revision' /tmp/wowforever.json)" \
    && git init /wow-ui-source \
    && cd /wow-ui-source \
    && git remote add origin https://github.com/Gethe/wow-ui-source.git \
    && git fetch --depth=1 origin "$revision" \
    && git sparse-checkout init --cone \
    && git sparse-checkout set Interface/AddOns \
    && git checkout --detach FETCH_HEAD \
    && test "$(git rev-parse HEAD)" = "$revision" \
    && test "$(git show HEAD:version.txt | tr -d '\r')" = "$version" \
    && git ls-tree -r --name-only HEAD Interface/AddOns/ | cut -d/ -f3- | LC_ALL=C sort > /tmp/actual.txt \
    && LC_ALL=C sort "/tmp/manifests/$WOW_UI_SIM_PROFILE.txt" > /tmp/expected.txt \
    && diff -u /tmp/expected.txt /tmp/actual.txt \
    && while IFS= read -r entry; do test -f "Interface/AddOns/$entry" || exit 1; done < "/tmp/manifests/$WOW_UI_SIM_PROFILE.txt" \
    && manifest_sha256="$(sha256sum "/tmp/manifests/$WOW_UI_SIM_PROFILE.txt" | cut -d' ' -f1)" \
    && printf 'profile=%s\nversion=%s\nsource=gethe-image-build\ngethe_revision=%s\nmanifest_sha256=%s\nfallback=none\n' "$WOW_UI_SIM_PROFILE" "$version" "$revision" "$manifest_sha256" > Interface/AddOns/.wow-ui-sim-blizzard-ui-provenance \
    && touch Interface/AddOns/.wow-ui-sim-blizzard-ui-complete \
    && rm -rf /wow-ui-source/.git

# =============================================================================
# Runtime Stage
# =============================================================================
FROM debian:bookworm-slim
ARG WOW_UI_SIM_PROFILE

RUN apt-get update && apt-get install -y --no-install-recommends \
    libvulkan1 mesa-vulkan-drivers ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy stripped binary from build stage.
COPY --from=builder /build/target/release/wow-sim /app/wow-sim
COPY --from=builder /cli-bundle/ /app/
COPY LICENSE THIRD-PARTY-NOTICES.md /app/
COPY --from=builder /THIRD-PARTY-LICENSES.txt /app/
COPY --from=builder /usr/share/doc/fonts-dejavu-core/copyright /app/licenses/fonts-dejavu-core.txt
COPY --from=builder /usr/share/doc/libicu72/copyright /app/licenses/libicu72.txt

# Debian 12 ICU code and data libraries, from the same builder package set.
COPY --from=builder /icu-runtime/ /usr/lib/x86_64-linux-gnu/

# Copy data directories from the build context.
# These are read at runtime and are NOT compiled into the binary.
#
# BlizzardUI: Blizzard's base UI Lua/XML, placed in the cache path the
# simulator checks. The .wow-ui-sim-blizzard-ui-complete marker is
# created in the blizzard-ui stage and tells the runtime the cache
# is ready, skipping the CASC sync attempt.
COPY --from=blizzard-ui /wow-ui-source/Interface/AddOns/ /root/.cache/wow-ui-sim/blizzard-ui/${WOW_UI_SIM_PROFILE}/AddOns/
COPY --from=builder /blizzard-ui-bundle/ /root/.cache/wow-ui-sim/blizzard-ui/${WOW_UI_SIM_PROFILE}/AddOns/
COPY --from=builder /spell-bundle/ /app/spells/wowforever/
COPY --from=builder /rarity-bundle/ /app/dungeon-score-rarity/

# TestFramework: assertion library loaded automatically by `run-tests`
COPY Interface/AddOns/TestFramework/ /app/Interface/AddOns/TestFramework/

# DejaVu fonts for text shaping fallback when CASC is unavailable.
# fontdb::load_system_fonts() picks these up from the standard path.
COPY --from=builder /usr/share/fonts/truetype/dejavu/ /usr/share/fonts/truetype/dejavu/

# Skip SavedVariables loading — no WTF directory is available in the image.
ENV WOW_SIM_NO_SAVED_VARS=1 \
    WOW_SIM_SOFTWARE_RENDER=1

ENTRYPOINT ["/app/wow-sim"]
