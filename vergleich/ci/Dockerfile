# Lokale Nachbildung des GitHub-Läufers ubuntu-24.04-arm (Test vor dem Hochladen)
FROM ubuntu:24.04
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
    clang libc++-dev libc++abi-dev python3 curl ca-certificates git patch make && rm -rf /var/lib/apt/lists/*
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
ENV PATH=/root/.cargo/bin:$PATH
