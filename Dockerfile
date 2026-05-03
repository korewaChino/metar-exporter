FROM rust:latest
WORKDIR /app
LABEL org.opencontainers.image.source="https://github.com/korewaChino/metar-exporter"
COPY . .

RUN cargo build --release

CMD ["target/release/metar-exporter"]
