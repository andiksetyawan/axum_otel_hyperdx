# Multi-stage build untuk Rust application
FROM rust:1.83-slim as builder

WORKDIR /app

# Install dependencies untuk build
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy Cargo files untuk caching dependencies
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build release binary
RUN cargo build --release

# Runtime stage - minimal image
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Copy binary dari builder
COPY --from=builder /app/target/release/axum-otel-hyperdx /app/axum-otel-hyperdx

# Expose port
EXPOSE 3000

# Set environment variables
ENV OTLP_ENDPOINT=http://hyperdx:4317
ENV RUST_LOG=info

# Run the application
CMD ["/app/axum-otel-hyperdx"]
