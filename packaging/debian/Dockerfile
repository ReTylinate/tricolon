FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates gcc git libc6-dev pkg-config dpkg-dev gzip rustc cargo \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
