# Dockerfile for Strom - Ubuntu 25.10 (Questing)-based multi-stage build with Zig cross-compilation

# Stage 1: Frontend builder - Build WASM frontend on native platform
# IMPORTANT: Always build on native platform - WASM output is platform-independent!
FROM --platform=$BUILDPLATFORM ubuntu:questing AS frontend-builder
WORKDIR /app

# Get native build platform architecture
ARG BUILDARCH

# Install Rust and dependencies
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y \
    curl \
    build-essential \
    && rm -rf /var/lib/apt/lists/* \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

# Install trunk for native platform and add WASM target
RUN TRUNK_ARCH=$(case ${BUILDARCH} in \
      amd64) echo "x86_64-unknown-linux-gnu" ;; \
      arm64) echo "aarch64-unknown-linux-gnu" ;; \
      *) echo "x86_64-unknown-linux-gnu" ;; \
    esac) && \
    curl -L https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-${TRUNK_ARCH}.tar.gz | \
    tar -xz -C /usr/local/bin && \
    rustup target add wasm32-unknown-unknown

# Install sccache (compiler cache backed by the self-hosted MinIO S3 bucket).
# It only activates when AWS credentials are mounted as build secrets (see the
# build step below); a plain `docker build` without secrets compiles normally.
ARG SCCACHE_VERSION=0.15.0
RUN ARCH="$(uname -m)" && \
    curl -fsSL "https://github.com/mozilla/sccache/releases/download/v${SCCACHE_VERSION}/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl.tar.gz" \
      | tar -xz -C /tmp && \
    install -m0755 "/tmp/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl/sccache" /usr/local/bin/sccache && \
    rm -rf /tmp/sccache-*
ENV SCCACHE_BUCKET=sccache \
    SCCACHE_ENDPOINT=https://olivedev-rustcache.minio-minio.auto.prod-se.osaas.io \
    SCCACHE_REGION=us-east-1 \
    SCCACHE_S3_USE_SSL=true

# Copy workspace
COPY . .

# Build frontend (WASM is platform-independent).
# sccache is enabled only when the credential secrets are present AND the cache
# backend is reachable. sccache validates its bucket on server start (fast
# non-zero exit if the bucket is missing or the endpoint is unreachable), so we
# probe with `sccache --start-server` and wrap rustc only on success. A broken
# cache degrades to an uncached build instead of failing the image build.
RUN --mount=type=secret,id=aws_access_key_id \
    --mount=type=secret,id=aws_secret_access_key \
    if [ -s /run/secrets/aws_access_key_id ]; then \
        export AWS_ACCESS_KEY_ID="$(cat /run/secrets/aws_access_key_id)" && \
        export AWS_SECRET_ACCESS_KEY="$(cat /run/secrets/aws_secret_access_key)" && \
        if timeout 30 sccache --start-server >/dev/null 2>&1; then \
            export RUSTC_WRAPPER=sccache; \
        else \
            echo "==> sccache backend unreachable - building without compile cache"; \
        fi; \
    fi && \
    cd frontend && trunk build --release && \
    { command -v sccache >/dev/null && [ -n "$RUSTC_WRAPPER" ] && sccache --show-stats || true; }

# Stage 2: Backend builder - Build backend with Zig cross-compilation support
# IMPORTANT: Must run on BUILD platform for cross-compilation tools (Zig) to work
FROM --platform=$BUILDPLATFORM ubuntu:questing AS backend-builder
WORKDIR /app

# Get build and target platform info for cross-compilation detection
ARG BUILDPLATFORM
ARG TARGETPLATFORM
ARG BUILDARCH
ARG TARGETARCH
ARG STROM_FEATURES=no-gui,efp,mxl

# Install Rust and base dependencies
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y \
    pkg-config \
    cmake \
    libclang-dev \
    curl \
    xz-utils \
    build-essential \
    && rm -rf /var/lib/apt/lists/* \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

# Install sccache (compiler cache backed by the self-hosted MinIO S3 bucket).
# Activates only when AWS credentials are mounted as build secrets in the build
# step below; a plain `docker build` without secrets compiles normally.
# When cross-compiling, this stage runs on the native BUILDPLATFORM, so the
# host-arch sccache binary is the correct one for the rustc that actually runs.
ARG SCCACHE_VERSION=0.15.0
RUN ARCH="$(uname -m)" && \
    curl -fsSL "https://github.com/mozilla/sccache/releases/download/v${SCCACHE_VERSION}/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl.tar.gz" \
      | tar -xz -C /tmp && \
    install -m0755 "/tmp/sccache-v${SCCACHE_VERSION}-${ARCH}-unknown-linux-musl/sccache" /usr/local/bin/sccache && \
    rm -rf /tmp/sccache-*
ENV SCCACHE_BUCKET=sccache \
    SCCACHE_ENDPOINT=https://olivedev-rustcache.minio-minio.auto.prod-se.osaas.io \
    SCCACHE_REGION=us-east-1 \
    SCCACHE_S3_USE_SSL=true

# Cross-compilation setup: Install Zig and ARM64 libraries when cross-compiling
# Uses Ubuntu ports.ubuntu.com for ARM64 packages (matching local setup)
RUN if [ "$BUILDPLATFORM" != "$TARGETPLATFORM" ] && [ "$TARGETARCH" = "arm64" ]; then \
    echo "==> Cross-compiling from $BUILDPLATFORM to $TARGETPLATFORM - Setting up Zig"; \
    # Install Zig for cross-compilation
    ZIG_VERSION="0.13.0" && \
    ZIG_ARCH=$(case ${BUILDARCH} in amd64) echo "x86_64" ;; arm64) echo "aarch64" ;; esac) && \
    ZIG_SHA256=$(case ${ZIG_ARCH} in \
        x86_64) echo "d45312e61ebcc48032b77bc4cf7fd6915c11fa16e4aad116b66c9468211230ea" ;; \
        aarch64) echo "041ac42323837eb5624068acd8b00cd5777dac4cf91179e8dad7a7e90dd0c556" ;; \
    esac) && \
    CZB_VERSION="0.22.3" && \
    CZB_SHA256=$(case ${ZIG_ARCH} in \
        x86_64) echo "6a014d41ba41ca4b69ca4c4819b9f78a41b0197b5d486904e31c1244e3686190" ;; \
        aarch64) echo "6f86a78cf8be222ac08a68a944ffd8a1ef9d455c504097f0ffbd8bcfbe434a55" ;; \
    esac) && \
    ZIG_TARBALL="zig-linux-${ZIG_ARCH}-${ZIG_VERSION}.tar.xz" && \
    # Prefer community mirror (faster, not throttled); fall back to upstream
    (curl -L --fail --retry 3 --retry-all-errors --retry-delay 2 \
        "https://zigmirror.hryx.net/zig/${ZIG_TARBALL}" \
        -o "/tmp/${ZIG_TARBALL}" || \
     curl -L --fail --retry 5 --retry-all-errors --retry-delay 3 \
        "https://ziglang.org/download/${ZIG_VERSION}/${ZIG_TARBALL}" \
        -o "/tmp/${ZIG_TARBALL}") && \
    echo "${ZIG_SHA256}  /tmp/${ZIG_TARBALL}" | sha256sum -c && \
    tar -xf "/tmp/${ZIG_TARBALL}" -C /usr/local && \
    mv /usr/local/zig-linux-${ZIG_ARCH}-${ZIG_VERSION} /usr/local/zig && \
    ln -sfn /usr/local/zig/zig /usr/local/bin/zig.bin && \
    printf '%s\n' '#!/bin/bash' \
      'args=()' \
      'for arg in "$@"; do' \
      '  case "$arg" in' \
      '    -Wl,--fix-cortex-a53-843419|--fix-cortex-a53-843419) ;;' \
      '    *) args+=("$arg") ;;' \
      '  esac' \
      'done' \
      'exec /usr/local/bin/zig.bin "${args[@]}"' \
      > /usr/local/bin/zig && \
    chmod 0755 /usr/local/bin/zig && \
    rm "/tmp/${ZIG_TARBALL}" && \
    # Install cargo-zigbuild from prebuilt binary (avoids ~10 min compile)
    CZB_TARGET="${ZIG_ARCH}-unknown-linux-gnu" && \
    curl -L --fail --retry 5 --retry-all-errors --retry-delay 3 \
        "https://github.com/rust-cross/cargo-zigbuild/releases/download/v${CZB_VERSION}/cargo-zigbuild-${CZB_TARGET}.tar.xz" \
        -o "/tmp/cargo-zigbuild.tar.xz" && \
    echo "${CZB_SHA256}  /tmp/cargo-zigbuild.tar.xz" | sha256sum -c && \
    tar -xf /tmp/cargo-zigbuild.tar.xz -C /tmp && \
    install -m 0755 "/tmp/cargo-zigbuild-${CZB_TARGET}/cargo-zigbuild" /root/.cargo/bin/cargo-zigbuild && \
    rm -rf /tmp/cargo-zigbuild.tar.xz "/tmp/cargo-zigbuild-${CZB_TARGET}" && \
    # Add Rust ARM64 target
    rustup target add aarch64-unknown-linux-gnu && \
    # Setup multi-arch for ARM64 (matching setup-arm64-cross.sh)
    dpkg --add-architecture arm64 && \
    # Update ubuntu.sources to specify amd64 architecture (archive.ubuntu.com doesn't have arm64)
    sed -i '/^Types: deb$/a Architectures: amd64' /etc/apt/sources.list.d/ubuntu.sources && \
    # Block ARM64 Python packages (critical - prevents apt from removing amd64 Python!)
    mkdir -p /etc/apt/preferences.d && \
    printf 'Package: python3*:arm64\nPin: release *\nPin-Priority: -1\n' > /etc/apt/preferences.d/block-arm64-python && \
    # Add ARM64 package sources from Ubuntu ports (questing = 25.10)
    echo "deb [arch=arm64] http://ports.ubuntu.com/ubuntu-ports questing main universe" > /etc/apt/sources.list.d/arm64-cross.list && \
    echo "deb [arch=arm64] http://ports.ubuntu.com/ubuntu-ports questing-updates main universe" >> /etc/apt/sources.list.d/arm64-cross.list && \
    echo "deb [arch=arm64] http://ports.ubuntu.com/ubuntu-ports questing-security main universe" >> /etc/apt/sources.list.d/arm64-cross.list && \
    apt-get update && \
    # Install ARM64 GStreamer development libraries
    apt-get install -y --no-install-recommends \
        libssl-dev:arm64 \
        libcairo2-dev:arm64 \
        libglib2.0-dev:arm64 \
        libgstreamer1.0-dev:arm64 \
        libgstreamer-plugins-base1.0-dev:arm64 \
        libgstreamer-plugins-bad1.0-dev:arm64 \
        cmake \
        libclang-dev && \
    rm -rf /var/lib/apt/lists/*; \
else \
    echo "==> Native build for $TARGETPLATFORM - Installing native GStreamer libs"; \
    apt-get update && apt-get install -y \
        libssl-dev \
        libcairo2-dev \
        libgstreamer1.0-dev \
        libgstreamer-plugins-base1.0-dev \
        libgstreamer-plugins-bad1.0-dev \
        cmake \
        libclang-dev && \
    rm -rf /var/lib/apt/lists/*; \
fi

# Copy entire project source
COPY . .

# Copy the built frontend dist from frontend-builder
# Note: Trunk.toml puts output in ../backend/dist relative to frontend/
COPY --from=frontend-builder /app/backend/dist backend/dist

# Build the backend (headless - no native GUI needed in Docker)
ENV RUST_BACKTRACE=1

# Git provenance for /api/version and --version-info. The build context has no .git/
# (see .dockerignore), so build.rs cannot shell out to git here and takes these instead.
# Declared immediately before the build so an earlier layer is not invalidated per commit.
ARG GIT_HASH
ARG GIT_TAG
ARG GIT_BRANCH
ENV GIT_HASH=${GIT_HASH} \
    GIT_TAG=${GIT_TAG} \
    GIT_BRANCH=${GIT_BRANCH}

# Cross-compilation: Use cargo-zigbuild with glibc 2.36 targeting (Raspberry Pi compatible)
# Native compilation: Use regular cargo build
# sccache: see the frontend stage — probe the backend and only wrap rustc when
# the cache is healthy, so a broken cache never fails the build.
RUN --mount=type=secret,id=aws_access_key_id \
    --mount=type=secret,id=aws_secret_access_key \
    if [ -s /run/secrets/aws_access_key_id ]; then \
        export AWS_ACCESS_KEY_ID="$(cat /run/secrets/aws_access_key_id)" && \
        export AWS_SECRET_ACCESS_KEY="$(cat /run/secrets/aws_secret_access_key)" && \
        if timeout 30 sccache --start-server >/dev/null 2>&1; then \
            export RUSTC_WRAPPER=sccache; \
        else \
            echo "==> sccache backend unreachable - building without compile cache"; \
        fi; \
    fi && \
    if [ "$BUILDPLATFORM" != "$TARGETPLATFORM" ] && [ "$TARGETARCH" = "arm64" ]; then \
    echo "==> Cross-compiling backend with Zig (targeting glibc 2.36)"; \
    export PKG_CONFIG_ALLOW_CROSS=1 && \
    export PKG_CONFIG_PATH=/usr/lib/aarch64-linux-gnu/pkgconfig && \
    export AARCH64_UNKNOWN_LINUX_GNU_OPENSSL_LIB_DIR=/usr/lib/aarch64-linux-gnu && \
    # Use C17 standard to avoid glibc 2.38+ C23 symbols (__isoc23_sscanf, __isoc23_strtol) \
    # that aws-lc-sys would otherwise use when built on Ubuntu 25.10 \
    # CFLAGS/CXXFLAGS for regular builds, CMAKE_C_FLAGS/CMAKE_CXX_FLAGS for CMake (aws-lc-sys) \
    export CFLAGS="-std=gnu17 -I/usr/include -I/usr/include/aarch64-linux-gnu" && \
    export CXXFLAGS="-std=gnu++17" && \
    export CMAKE_C_FLAGS="-std=gnu17" && \
    export CMAKE_CXX_FLAGS="-std=gnu++17" && \
    export RUSTFLAGS="-L /usr/lib/aarch64-linux-gnu" && \
    cargo zigbuild --release --package strom --no-default-features --features ${STROM_FEATURES} --target aarch64-unknown-linux-gnu.2.36 && \
    # Move the binary to expected location (cargo-zigbuild puts it in target/aarch64-unknown-linux-gnu/release)
    mkdir -p target/release && \
    cp target/aarch64-unknown-linux-gnu/release/strom target/release/strom; \
else \
    echo "==> Native build for $TARGETPLATFORM"; \
    cargo build --release --package strom --features ${STROM_FEATURES}; \
fi && \
    { command -v sccache >/dev/null && [ -n "$RUSTC_WRAPPER" ] && sccache --show-stats || true; }

# List of the linked third-party software and its licence texts.
RUN docker/third-party.sh strom /third-party

# Stage 3: MXL SDK — libmxl.so + libgstmxl.so (mxlsrc / mxlsink).
# Built for the target platform. Strom loads gstmxl at runtime; the SDK is
# not a compile-time crate dependency (gstreamer-rs 0.24 vs Strom 0.25).
FROM ubuntu:questing AS mxl-sdk
ARG MXL_REF=v1.1.0
ENV DEBIAN_FRONTEND=noninteractive \
    MXL_REF=${MXL_REF} \
    VCPKG_ROOT=/opt/vcpkg \
    INSTALL_PREFIX=/usr/local \
    WORK_DIR=/tmp/mxl-sdk-build \
    MXL_DIST_DIR=/opt/mxl-dist \
    PATH="/root/.cargo/bin:${PATH}"

RUN apt-get update && apt-get install -y --no-install-recommends \
        git \
        cmake \
        ninja-build \
        build-essential \
        curl \
        zip \
        unzip \
        tar \
        pkg-config \
        python3 \
        ca-certificates \
        libclang-dev \
        libgstreamer1.0-dev \
        libgstreamer-plugins-base1.0-dev \
    && rm -rf /var/lib/apt/lists/* \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable

COPY scripts/setup/mxl/install-mxl-sdk.sh /tmp/install-mxl-sdk.sh
RUN bash /tmp/install-mxl-sdk.sh \
    && test -e /opt/mxl-dist/lib/libmxl.so \
    && test -e /opt/mxl-dist/gstreamer-1.0/libgstmxl.so

COPY docker/third-party.sh /tmp/third-party.sh
RUN bash /tmp/third-party.sh mxl /third-party "${WORK_DIR}"

# Stage 4: Runtime - Minimal runtime image with Ubuntu 25.10 (questing) for GStreamer 1.26
FROM ubuntu:questing AS runtime
WORKDIR /app

# TARGETARCH is set automatically by docker buildx (e.g. amd64, arm64).
# We use it to fetch the right architecture of our patched GStreamer plugins.
ARG TARGETARCH

# Install GStreamer runtime dependencies
# Note: Ubuntu Plucky (25.04) reached EOL before the nvcodec fix (Bug #2109413) was released.
# Ubuntu Questing (25.10) includes the fix in gstreamer1.0-plugins-bad 1.26.3+.
#
# IMPORTANT: gstreamer1.0-gl and EGL/GBM libraries are required for CUDA-GL interop:
# - gstreamer1.0-gl: GL plugins (glupload, gldownload, glcolorconvert)
# - libegl1, libegl-mesa0, libgbm1: Headless EGL/GBM rendering (no X11 required)
# - libgl1-mesa-dri: Mesa DRI drivers for software fallback
# The nvidia-container-toolkit mounts NVIDIA GL libraries at runtime via --gpus all
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y \
        libgstreamer1.0-0 \
        libgstreamer-plugins-base1.0-0 \
        gstreamer1.0-plugins-base \
        gstreamer1.0-plugins-good \
        libgstreamer-plugins-bad1.0-0 \
        gstreamer1.0-plugins-bad \
        gstreamer1.0-plugins-ugly \
        gstreamer1.0-libav \
        gstreamer1.0-nice \
        gstreamer1.0-tools \
        gstreamer1.0-gl \
        libegl1 \
        libegl-mesa0 \
        libgbm1 \
        libgl1-mesa-dri \
        graphviz \
        ca-certificates \
        dbus \
        avahi-daemon \
    && rm -rf /var/lib/apt/lists/*

# Override the distro-shipped decklink plugin with our patched build, which
# adds the `capture-group` property to decklinkvideosrc for synchronized
# capture group support (see tools/patched-gstreamer-plugins/README.md).
# The patched .so is forward-ABI-compatible with the runtime gstreamer 1.26
# in this image because it was built against the 1.22 ABI.
ARG PATCHED_PLUGINS_TAG=patched-plugins-v1.0-gst1.22.12
ARG PATCHED_PLUGINS_REPO=Eyevinn/strom
# Pin each artifact by digest. A GitHub release asset can be replaced in place,
# so fetching by tag alone means a substituted .so would be written straight
# into a system library path and loaded into the strom process, with nothing in
# the build failing. Download to a temporary path, verify, then install.
ARG PATCHED_DECKLINK_SHA256_AMD64=ffdcb4f89e3fd91deb1926bbca57adf02d67e89a8db1c265a62f5d4885a69e5b
ARG PATCHED_DECKLINK_SHA256_ARM64=75309b22382e834f3caa25b9e177120f56826bdde231a00d66dd54866d3a090b
RUN apt-get update && apt-get install -y --no-install-recommends curl \
    && case "${TARGETARCH}" in \
         amd64) expected="${PATCHED_DECKLINK_SHA256_AMD64}" ;; \
         arm64) expected="${PATCHED_DECKLINK_SHA256_ARM64}" ;; \
         *) echo "No pinned libgstdecklink digest for TARGETARCH=${TARGETARCH}" >&2; exit 1 ;; \
       esac \
    && curl -fsSL \
        "https://github.com/${PATCHED_PLUGINS_REPO}/releases/download/${PATCHED_PLUGINS_TAG}/libgstdecklink-linux-${TARGETARCH}.so" \
        -o /tmp/libgstdecklink.so \
    && echo "${expected}  /tmp/libgstdecklink.so" | sha256sum -c - \
    && install -m 0644 /tmp/libgstdecklink.so \
        "/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0/libgstdecklink.so" \
    && rm -f /tmp/libgstdecklink.so \
    && apt-get remove -y curl \
    && apt-get autoremove -y \
    && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from backend-builder to /app
COPY --from=backend-builder /app/target/release/strom /app/strom

# Bake libmxl + gstmxl. Fail the image if gst-inspect cannot load the plugin.
COPY --from=mxl-sdk /opt/mxl-dist /opt/mxl-dist
RUN set -euo pipefail \
    && cp -a /opt/mxl-dist/lib/. /usr/local/lib/ \
    && install -m0755 /opt/mxl-dist/gstreamer-1.0/libgstmxl.so \
        "/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0/libgstmxl.so" \
    && rm -rf /opt/mxl-dist \
    && ldconfig \
    && test -e /usr/local/lib/libmxl.so \
    && GST_REGISTRY=/tmp/gst-registry-bake.bin gst-inspect-1.0 mxlsrc >/dev/null \
    && GST_REGISTRY=/tmp/gst-registry-bake.bin gst-inspect-1.0 mxlsink >/dev/null \
    && PLUGIN="/usr/lib/$(uname -m)-linux-gnu/gstreamer-1.0/libgstmxl.so" \
    && if grep -a -q 'Linux-Clang-Release/lib/libmxl.so' "${PLUGIN}"; then \
         echo "error: libgstmxl.so still embeds the MXL build-tree libmxl path" >&2; exit 1; \
       fi \
    && grep -a -q '/usr/local/lib/libmxl.so' "${PLUGIN}" \
    && mkdir -p /tmp/mxl-bake-domain \
    && GST_REGISTRY=/tmp/gst-registry-bake.bin gst-launch-1.0 -q videotestsrc num-buffers=1 \
         ! videoconvert \
         ! video/x-raw,format=v210,width=1280,height=720,framerate=25/1 \
         ! mxlsink domain=/tmp/mxl-bake-domain flow-id=aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee sync=false async=false \
    && rm -rf /tmp/mxl-bake-domain /tmp/gst-registry-bake.bin /root/.cache/gstreamer-1.0

# Third-party software and licence texts. The Ubuntu packages bring their own
# texts in /usr/share/doc/<package>/copyright.
COPY LICENSE-MIT LICENSE-APACHE /usr/share/doc/strom/
COPY --from=mxl-sdk /third-party/licenses/ /usr/share/doc/strom/licenses/
COPY --from=backend-builder /third-party/licenses/ /usr/share/doc/strom/licenses/
COPY --from=mxl-sdk /third-party/rows /tmp/rows-mxl
COPY --from=backend-builder /third-party/rows /tmp/rows-strom
COPY docker/third-party.sh /tmp/third-party.sh
RUN bash /tmp/third-party.sh page /tmp/rows-mxl /tmp/rows-strom \
        > /usr/share/doc/strom/THIRD_PARTY_LICENSES.md \
    && dpkg-query -W > /usr/share/doc/strom/ubuntu-packages.txt \
    && rm /tmp/rows-mxl /tmp/rows-strom /tmp/third-party.sh

# Copy setup scripts for optional host/container configuration (NDI, NVIDIA, etc.)
COPY scripts/setup /app/scripts/setup

# Image identity. CI passes the git SHA and the MXL tag commit.
ARG GIT_REVISION=unknown
# Commit of the MXL_REF tag v1.1.0.
ARG MXL_REVISION=8f3f1096e804bfb822eb959cdf2fc23199a7d15d
LABEL org.opencontainers.image.source="https://github.com/leeo86/strom" \
      org.opencontainers.image.revision="${GIT_REVISION}" \
      org.opencontainers.image.licenses="(MIT OR Apache-2.0) AND Apache-2.0 AND MPL-2.0 AND LGPL-2.1-or-later AND LGPL-3.0-or-later AND GPL-2.0-or-later" \
      io.dmf.mxl.revision="${MXL_REVISION}"

# Set environment variables
ENV RUST_LOG=info
# No STROM_PORT here: the default is 8080 in the code, and a baked-in value
# disagrees with PORT or NMOS_PORT set at run time (exit at startup).
# No CONFIG_DIR here for the same reason: STATE_DIR is a second name for it.
ENV STROM_DATA_DIR=/config

# The process runs as uid 1000. NVIDIA device nodes are provided by the
# container runtime (--gpus); NVENC does not need root inside the image.
# NDI mDNS (Avahi) is skipped unless the container is started as root.
# Ubuntu already ships uid/gid 1000. Reuse that account when it exists.
RUN if ! getent group 1000 >/dev/null; then groupadd --gid 1000 strom; fi \
    && if ! getent passwd 1000 >/dev/null; then \
         useradd --uid 1000 --gid 1000 --create-home --shell /usr/sbin/nologin strom; \
       fi \
    && mkdir -p /config \
    && chown -R 1000:1000 /config /app

# Enable all NVIDIA driver capabilities (needed for NVENC/NVDEC video encoding/decoding)
ENV NVIDIA_DRIVER_CAPABILITIES=all

# Headless GStreamer GL configuration for CUDA-GL interop
# GST_GL_WINDOW=egl-device: Use EGL device extension - direct GPU access without display server
# GST_GL_PLATFORM=egl: Use EGL platform (not GLX which requires X11)
# This enables true zero-copy CUDA-GL interop for glupload/gldownload/glcolorconvert
# The nvidia-container-toolkit mounts NVIDIA's EGL libraries at runtime via --gpus all
ENV GST_GL_WINDOW=egl-device
ENV GST_GL_PLATFORM=egl

# Add NVIDIA EGL vendor config (nvidia-container-toolkit mounts libEGL_nvidia.so but not the ICD file)
# This tells libglvnd to use NVIDIA's EGL implementation for CUDA-GL interop
RUN mkdir -p /usr/share/glvnd/egl_vendor.d && \
    echo '{"file_format_version":"1.0.0","ICD":{"library_path":"libEGL_nvidia.so.0"}}' \
    > /usr/share/glvnd/egl_vendor.d/10_nvidia.json

# Copy entrypoint script. Avahi starts only when the container is root.
COPY docker/strom/entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh

# Do not ship a GStreamer registry from this GPU-less builder. gst-inspect /
# gst-launch during the bake cache nvcodec as 0 features; every container then
# skips NVENC even when --gpus all and libcuda work. Runtime regenerates the
# registry on first use with whatever GPU is actually visible.
RUN rm -rf /root/.cache/gstreamer-1.0 /tmp/gst-registry-bake.bin

# Drop root after the image files are in place. Later RUN steps need /usr and /root.
USER 1000

# Expose the server port
EXPOSE 8080

ENTRYPOINT ["/entrypoint.sh"]
CMD ["/app/strom"]
