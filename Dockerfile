# ── Stage 1: Build ────────────────────────────────────────────────────────────
FROM rust:trixie AS builder

ARG DX_VERSION=0.7.3
ARG DX_TRIPLE=x86_64-unknown-linux-gnu

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    binaryen \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown

# Download pre-built dioxus-cli binary
RUN curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-${DX_TRIPLE}.tar.gz" \
    | tar -xz -C /usr/local/bin dx

WORKDIR /app
COPY . .

RUN dx build --release --package oxidize

# Stage the server binary at a fixed path regardless of target triple
RUN cp /app/target/${DX_TRIPLE}/server-release/oxidize /app/server

# ── Stage 2: Runtime ──────────────────────────────────────────────────────────
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --chmod=755 --from=builder /app/server ./oxidize
COPY --from=builder /app/target/dx/oxidize/release/web/public ./public

# Bind on all interfaces so Docker's port mapping works
ENV IP=0.0.0.0
ENV PORT=8080

# Store the database outside the container filesystem
ENV OXIDIZE_DB_PATH=/data/oxidize.db
VOLUME ["/data"]

EXPOSE 8080

CMD ["./oxidize"]
