image_tag := "ghcr.io/korewachino/metar-exporter:latest"

build:
    podman build -t {{image_tag}} .
push:
    podman push {{image_tag}}

run:
    podman run -e ICAO_ID=VTBS {{image_tag}}