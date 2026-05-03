FROM rust:latest as builder
WORKDIR /app
LABEL org.opencontainers.image.source="https://github.com/korewaChino/metar-exporter"
COPY . .

RUN cargo build --release

FROM debian:latest
WORKDIR /app
COPY --from=builder /app/target/release/metar-exporter /app

CMD ["/app/metar-exporter"]
