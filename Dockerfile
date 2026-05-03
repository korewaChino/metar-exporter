FROM rust:latest as builder
WORKDIR /app
LABEL org.opencontainers.image.source="https://github.com/korewaChino/metar-exporter"
COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && \
    cp /app/target/release/metar-exporter /app/metar-exporter

FROM debian:latest
WORKDIR /app
COPY --from=builder /app/metar-exporter /app
RUN apt update && apt install -y ca-certificates

CMD ["/app/metar-exporter"]
