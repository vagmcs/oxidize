# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM ubuntu:24.04 AS builder

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    binaryen \
    curl \
    ca-certificates \
    build-essential \
    && rm -rf /var/lib/apt/lists/*

# Install Rust via rustup
RUN curl https://sh.rustup.rs -sSf | sh -s -- -y --default-toolchain stable
ENV PATH="/root/.cargo/bin:${PATH}"

RUN rustup target add wasm32-unknown-unknown

# Download pre-built dioxus-cli binary to avoid OOM during compilation
RUN set -eux; \
    DX_VERSION="0.7.3"; \
    ARCH="$(uname -m)"; \
    case "$ARCH" in \
        aarch64) TRIPLE="aarch64-unknown-linux-gnu" ;; \
        x86_64)  TRIPLE="x86_64-unknown-linux-gnu" ;; \
        *) echo "Unsupported arch: $ARCH" && exit 1 ;; \
    esac; \
    curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-${TRIPLE}.tar.gz" \
        | tar -xz -C /usr/local/bin dx; \
    chmod +x /usr/local/bin/dx

WORKDIR /app
COPY . .

RUN dx build --release --package oxidize

# Stage the server binary at a fixed path regardless of target triple
RUN find /app/target -path "*/server-release/oxidize" -not -name "*.d" -type f \
    -exec cp {} /app/server \;

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM ubuntu:24.04

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/server ./oxidize
COPY --from=builder /app/target/dx/oxidize/release/web/public ./public
RUN chmod +x ./oxidize

# Bind on all interfaces so Docker's port mapping works
ENV IP=0.0.0.0
ENV PORT=8080

# Store the database outside the container filesystem
ENV OXIDIZE_DB_PATH=/data/oxidize.db
VOLUME ["/data"]

EXPOSE 8080

CMD ["./oxidize"]
