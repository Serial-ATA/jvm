FROM debian:trixie-slim AS boot-jdk
ARG JAVA_VERSION
RUN : "${JAVA_VERSION:?Build argument JAVA_VERSION is required.}"

RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Download Boot JDK for building OpenJDK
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

FROM debian:trixie-slim AS jtreg-jdk
ARG JTREG_JDK
RUN : "${JTREG_JDK:?Build argument JTREG_JDK is required.}"

RUN apt-get update && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# TODO: Keep an eye on `jtreg`, see if this step can be removed eventually

# Download separate JDK for building jtreg
RUN set -eux; \
    ARCH=$(dpkg --print-architecture); \
    case "$ARCH" in \
        amd64) JDK_ARCH="x64" ;; \
        arm64) JDK_ARCH="aarch64" ;; \
        *) echo "Unsupported architecture: $ARCH" >&2; exit 1 ;; \
    esac; \
    curl -fsSL "https://api.adoptium.net/v3/binary/latest/${JTREG_JDK}/ga/linux/${JDK_ARCH}/jdk/hotspot/normal/eclipse?project=jdk" -o /tmp/jdk.tar.gz; \
    mkdir -p /opt/jdk; \
    tar -xzf /tmp/jdk.tar.gz -C /opt/jdk --strip-components=1; \
    rm -f /tmp/jdk.tar.gz

FROM debian:trixie-slim AS openjdk-source
RUN apt-get update && apt-get install -y git

ARG JAVA_VERSION
ARG OPENJDK_TAG=jdk-${JAVA_VERSION}+0

WORKDIR /src
RUN git clone --depth 1 --branch ${OPENJDK_TAG} https://github.com/openjdk/jdk.git .

FROM debian:trixie-slim AS jtreg
ARG JTREG_TAG
RUN : "${JTREG_TAG:?Build argument JTREG_TAG is required.}"

RUN apt-get update && apt-get install -y git curl ca-certificates zip unzip make \
    && rm -rf /var/lib/apt/lists/*

COPY --from=jtreg-jdk /opt/jdk /opt/jdk
RUN git clone --depth 1 --branch ${JTREG_TAG} https://github.com/openjdk/jtreg.git /jtreg-src \
    && cd /jtreg-src \
    && bash make/build.sh --jdk /opt/jdk \
    && mv build/images/jtreg /opt/jtreg \
    && rm -rf /jtreg-src

FROM debian:trixie AS openjdk-build

RUN apt-get update && apt-get install -y \
    build-essential autoconf automake libtool pkg-config \
    file zip unzip ca-certificates curl \
    libx11-dev libxext-dev libxrender-dev libxrandr-dev \
    libxtst-dev libxt-dev libcups2-dev libfontconfig1-dev \
    libasound2-dev && rm -rf /var/lib/apt/lists/*

COPY --from=boot-jdk /opt/boot-jdk /opt/boot-jdk
COPY --from=jtreg /opt/jtreg /opt/jtreg
COPY --from=openjdk-source /src /src
WORKDIR /src

RUN bash configure \
      --with-boot-jdk=/opt/boot-jdk \
      --with-jtreg=/opt/jtreg \
      --with-conf-name=release \
      --enable-jtreg-failure-handler=no \
    && make CONF_NAME=release jdk-image test-image-hotspot-jtreg-native test-image-lib-native

FROM debian:trixie-slim AS test-openjdk

RUN apt-get update && apt-get install -y \
    make bash file zip unzip procps ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=jtreg /opt/jtreg /opt/jtreg
COPY --from=openjdk-source /src /src
COPY --from=openjdk-build /src/build/release/images/jdk /opt/jdk
COPY --from=openjdk-build /src/build/release/images/test /opt/test-image
COPY --from=sj-release /opt/jdk /opt/java

COPY docker/run-tests.sh /usr/local/bin/run-tests.sh

ENV JAVA_HOME=/opt/jdk
ENV PATH="/opt/jdk/bin:${PATH}"
WORKDIR /src

CMD ["/usr/local/bin/run-tests.sh"]