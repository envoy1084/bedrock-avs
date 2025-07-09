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
COPY . .

# Compile just the executor binary
# RUN cargo build --release --package executor && strip target/release/executor
RUN cargo install --path crates/executor --locked --root /out && strip /out/bin/executor

# -------- Runtime Stage (distroless = tiny & secure) --------
FROM gcr.io/distroless/cc
COPY --from=builder /out/bin/executor /usr/local/bin/executor

USER nonroot:nonroot
WORKDIR /app
ENTRYPOINT ["/usr/local/bin/executor"]
