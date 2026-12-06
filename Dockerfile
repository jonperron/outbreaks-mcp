# Stdio MCP server. Run with: docker run -i --rm -e OUTBREAKS_API_URL=... \
#   -e OUTBREAKS_APP_ID=... -e OUTBREAKS_TOKEN=... outbreaks-mcp

# ---- Stage 1: build the release binary ----
FROM rust:1.94-slim AS builder
WORKDIR /build

# Compile dependencies against a stub main first, so source edits do not
# rebuild every dependency.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src

COPY src ./src
# The stub was newer than the copied sources; bump mtime so cargo rebuilds.
RUN touch src/main.rs && cargo build --release --locked

# ---- Stage 2: runtime ----
FROM debian:trixie-slim
# reqwest's rustls uses the platform verifier, which reads the system CA bundle.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home outbreaks

COPY --from=builder /build/target/release/outbreaks-mcp /usr/local/bin/outbreaks-mcp

USER outbreaks
ENTRYPOINT ["/usr/local/bin/outbreaks-mcp"]
