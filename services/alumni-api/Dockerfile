# syntax=docker/dockerfile:1.7
FROM rust:1.98-slim AS build
# utoipa-swagger-ui downloads Swagger UI with curl during the build.
RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
# The cargo registry and target caches survive between builds, so dependency
# compilation is reused. Only the crate itself recompiles after a source change.
COPY Cargo.toml Cargo.lock ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    touch src/main.rs && cargo build --release && cp target/release/alumni-api /app/alumni-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/alumni-api /app/alumni-api
EXPOSE 8080
CMD ["/app/alumni-api"]
