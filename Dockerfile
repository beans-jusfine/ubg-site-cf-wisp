# Build the maintained standalone Rust Wisp server (Epoxy Server).
FROM rust:1.88-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends git build-essential pkg-config ca-certificates \
    && rm -rf /var/lib/apt/lists/*
ARG EPOXY_REF=9cde724aea1a0f5e46b1c962b3d19ca1389af074
RUN git clone --depth 1 --branch "${EPOXY_REF}" https://github.com/MercuryWorkshop/epoxy-tls.git /src/epoxy-tls
WORKDIR /src/epoxy-tls
RUN cargo build --release -p epoxy-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libgcc-s1 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=builder /src/epoxy-tls/target/release/epoxy-server /usr/local/bin/epoxy-server
COPY epoxy.toml /etc/epoxy.toml
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/epoxy-server", "/etc/epoxy.toml"]
