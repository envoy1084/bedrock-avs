# -------- Chef Stage (dependency graph + caching) --------
FROM lukemathwalker/cargo-chef:latest-rust-1.88 AS chef
WORKDIR /app

# Copy manifests only to generate recipe
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# -------- Builder Stage (compile actual code) --------
FROM lukemathwalker/cargo-chef:latest-rust-1.88 AS builder
WORKDIR /app

# Install build dependencies if needed (most are already included)
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Install RISC Zero toolchain via rzup
RUN curl -L https://risczero.com/install | bash && \
    /root/.risc0/bin/rzup install

# Add RISC Zero to PATH
ENV PATH="/root/.risc0/bin:$PATH"

COPY --from=chef /app/recipe.json recipe.json
RUN cargo chef cook --recipe-path recipe.json

# Now copy actual source code
# Root
COPY Cargo.toml Cargo.lock ./

# Validator
COPY crates/validator/Cargo.toml crates/validator/
COPY crates/validator/src crates/validator/src

# Core
COPY crates/core/Cargo.toml crates/core/
COPY crates/core/src crates/core/src

# Programs
COPY crates/programs/Cargo.toml crates/programs/build.rs crates/programs/
COPY crates/programs/src crates/programs/src

# Guest Program
COPY crates/programs/guest/Cargo.toml crates/programs/guest/Cargo.lock crates/programs/guest/
COPY crates/programs/guest/src crates/programs/guest/src

# Compile just the validator binary
RUN cargo install --path crates/validator --locked --root /out && strip /out/bin/validator

FROM debian:stable-slim AS runtime
RUN apt-get update && apt-get install -y \
    libssl3 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /out/bin/validator /usr/local/bin/validator
COPY --from=builder /root/.risc0 /root/.risc0
ENV PATH="/root/.risc0/bin:$PATH"

WORKDIR /app
ENTRYPOINT ["/usr/local/bin/validator"]
