FROM --platform=linux/arm64 mcr.microsoft.com/devcontainers/base:ubuntu-24.04@sha256:309df9dde7aeb9e734a8f7ead76ab4d18ee4eb17b6047d2a2d008fa52fdea67b

ARG NODE_VERSION=26.15.1
ARG PNPM_VERSION=12.30.1
ARG CARGO_DENY_VERSION=0.22.3
ARG LLVM_MAJOR=23

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl gnupg xz-utils build-essential pkg-config libwebkit2gtk-4.1-dev \
    && install -d /etc/apt/keyrings \
    && curl -fsSL https://apt.llvm.org/llvm-snapshot.gpg.key | gpg --dearmor -o /etc/apt/keyrings/apt.llvm.org.gpg \
    && echo "deb [signed-by=/etc/apt/keyrings/apt.llvm.org.gpg] https://apt.llvm.org/noble/ llvm-toolchain-noble-${LLVM_MAJOR} main" > /etc/apt/sources.list.d/llvm.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends llvm-23 llvm-23-dev clang-23 \
    && update-alternatives --install /usr/bin/clang clang /usr/bin/clang-23 100 \
    && update-alternatives --install /usr/bin/llvm-config llvm-config /usr/bin/llvm-config-23 100 \
    && rm -rf /var/lib/apt/lists/*

RUN curl -fsSL "https://nodejs.org/dist/v${NODE_VERSION}/node-v${NODE_VERSION}-linux-arm64.tar.xz" \
      | tar -xJ -C /usr/local --strip-components=1 \
    && npm install -g pnpm@${PNPM_VERSION}

USER vscode
ENV PATH=/home/vscode/.cargo/bin:${PATH}
RUN curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal \
    && rustup toolchain install stable --profile minimal \
    && cargo +stable install --locked cargo-deny@${CARGO_DENY_VERSION} \
    && rustup toolchain uninstall stable
