FROM debian:trixie-slim AS boot-jdk
ARG JAVA_VERSION
RUN : "${JAVA_VERSION:?Build argument JAVA_VERSION is required.}"

RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Download a Boot JDK matching $JAVA_VERSION from jdk.java.net
RUN set -eux; \
    ARCH=$(dpkg --print-architecture); \
    case "$ARCH" in \
        amd64) JDK_ARCH="x64" ;; \
        arm64) JDK_ARCH="aarch64" ;; \
        *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;; \
    esac; \
    JDK_URL=$(curl -fsSL "https://jdk.java.net/${JAVA_VERSION}/" \
        | grep -oE "https://download\.java\.net/[^\"]*linux-${JDK_ARCH}_bin\.tar\.gz" \
        | head -n 1); \
    test -n "$JDK_URL"; \
    curl -fsSL "$JDK_URL" -o /tmp/boot-jdk.tar.gz; \
    EXPECTED_SHA256=$(curl -fsSL "${JDK_URL}.sha256" | awk '{ print $1 }'); \
    echo "${EXPECTED_SHA256}  /tmp/boot-jdk.tar.gz" | sha256sum -c -; \
    mkdir -p /opt/boot-jdk; \
    tar -xzf /tmp/boot-jdk.tar.gz -C /opt/boot-jdk --strip-components=1; \
    rm -f /tmp/boot-jdk.tar.gz

FROM lukemathwalker/cargo-chef:latest-rust-1-trixie AS chef
WORKDIR /app

COPY rust-toolchain.toml .
RUN rustup show active-toolchain

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
RUN apt-get update && apt-get install -y --no-install-recommends python3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=ghcr.io/casey/just:latest /just /usr/local/bin/
COPY --from=planner /app/recipe.json recipe.json

ARG JUST_TARGET=release
RUN set -eux; \
    HOST_TRIPLE=$(rustc -vV | awk '/host:/ { print $2 }'); \
    case "$JUST_TARGET" in \
        debug) \
            CARGO_UNSTABLE_UNSTABLE_OPTIONS=true cargo chef cook --profile dev --workspace --target "$HOST_TRIPLE" --recipe-path recipe.json \
            ;; \
        release) \
            CARGO_UNSTABLE_UNSTABLE_OPTIONS=true cargo chef cook --release --workspace --target "$HOST_TRIPLE" --recipe-path recipe.json \
            ;; \
        release-asan) \
            : "skipping cook for profile `release-asan`, cargo-chef does not forward -Z build-std" \
            ;; \
        *) \
            echo "Unsupported JUST_TARGET: $JUST_TARGET" >&2; exit 1 \
            ;; \
    esac

COPY --from=boot-jdk /opt/boot-jdk /opt/boot-jdk
COPY . .

# The explicit host triple is needed for ASan, but doesn't hurt to have for all the targets
RUN set -eux; \
    HOST_TRIPLE=$(rustc -vV | awk '/host:/ { print $2 }'); \
    case "$JUST_TARGET" in \
        debug) PROFILE="debug" ;; \
        release|release-asan) PROFILE="release" ;; \
        *) echo "Unsupported JUST_TARGET: $JUST_TARGET" >&2; exit 1 ;; \
    esac; \
    just "$JUST_TARGET"; \
    BOOT_JDK=/opt/boot-jdk just dist --profile "$PROFILE" --target "$HOST_TRIPLE" --no-native-libs

FROM debian:trixie-slim AS runtime
WORKDIR /app

COPY --from=builder /app/build/dist /opt/jdk

ENV JAVA_HOME=/opt/jdk
ENV PATH="/opt/jdk/bin:${PATH}"

ENTRYPOINT ["/opt/jdk/bin/java"]
