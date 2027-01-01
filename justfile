#!/usr/bin/env just --justfile
# -----------------------------------------------------------------------------
# VERSIONING:
# -----------------------------------------------------------------------------

export JAVA_VERSION := "28"
export TARGET_OPENJDK_TAG := "jdk-28+26"
export JTREG_JDK := "25"
export JTREG_TAG := "jtreg-8.3+1"

# -----------------------------------------------------------------------------
# TARGETS:
# -----------------------------------------------------------------------------

PROJECT_ROOT := justfile_directory()
PYTHON_VENV := PROJECT_ROOT / ".venv"
GENERATED_DIR := PROJECT_ROOT / "generated"
BUILD_DIR := PROJECT_ROOT / "build"
DIST_DIR := BUILD_DIR / "dist"
OUT_DIR := BUILD_DIR / "out"
TEST_DIR := BUILD_DIR / "test"
HOST_TRIPLE := `rustc -vV | awk '/host:/ { print $2 }'`

default: debug

# Clean up all build artifacts
clean:
    cargo clean
    rm -rf {{ DIST_DIR }} {{ OUT_DIR }} {{ TEST_DIR }} {{ GENERATED_DIR }}

# Run `cargo test`
test *ARGS: debug
    just dist --profile debug --target {{ HOST_TRIPLE }} --no-native-libs
    TEST_JAVA_HOME={{ DIST_DIR }} RUSTFLAGS="-C prefer-dynamic" cargo -Z unstable-options test {{ ARGS }}

# Test against the OpenJDK test suite
test-jdk test="hotspot:tier1":
    just _build-image release

    mkdir -p "{{ TEST_DIR }}"
    docker build --progress=plain -t sj-test \
        --build-arg JAVA_VERSION={{ JAVA_VERSION }} \
        --build-arg OPENJDK_TAG={{ TARGET_OPENJDK_TAG }} \
        --build-arg JTREG_JDK={{ JTREG_JDK }} \
        --build-arg JTREG_TAG={{ JTREG_TAG }} \
        -f {{ "docker" / "test.Dockerfile" }} .
    docker run --rm \
        -e TEST={{ test }} \
        -e HOST_UID=$(id -u) \
        -e HOST_GID=$(id -g) \
        -v "{{ TEST_DIR }}:/results" \
        sj-test

# Run `cargo clippy`
lint *ARGS:
    cargo -Z unstable-options clippy {{ ARGS }}

# Run `cargo doc`
doc *ARGS:
    cargo -Z unstable-options doc {{ ARGS }}

# Build the entire project in debug
debug:
    cargo -Z unstable-options build --workspace --target {{ HOST_TRIPLE }}

# Build the entire project in release
release:
    cargo -Z unstable-options build --release --workspace --target {{ HOST_TRIPLE }}

_build-image JUST_TARGET:
    docker build -t sj-{{ JUST_TARGET }} \
        --build-arg JAVA_VERSION={{ JAVA_VERSION }} \
        --build-arg JUST_TARGET={{ JUST_TARGET }} \
        -f docker/build.Dockerfile .

# Build the entire project in release with ASan
release-asan:
    RUSTFLAGS="--cfg asan -Z sanitizer=address -C force-frame-pointers=yes -C link-arg=-Wl,--export-dynamic-symbol=__asan_* -C link-arg=-Wl,--export-dynamic-symbol=__sanitizer_* -C link-arg=-Wl,--export-dynamic-symbol=__lsan_* -C link-arg=-Wl,--export-dynamic-symbol=__ubsan_*" cargo -Z unstable-options -Z build-std build --release --workspace --target {{ HOST_TRIPLE }}

native-debug:
    cargo -Z unstable-options build -p native-meta

native-release:
    cargo -Z unstable-options build --release -p native-meta

native: native-debug

dist *ARGS:
    PYTHONPATH={{ PROJECT_ROOT }} python3 {{ BUILD_DIR }}/entry.py {{ ARGS }}

_venv:
    python -m venv {{ PYTHON_VENV }}
    {{ PYTHON_VENV }}/bin/python -m pip install --upgrade pip
    {{ PYTHON_VENV }}/bin/python -m pip install -r {{ PROJECT_ROOT }}/scripts/requirements.txt

script name *ARGS: _venv
    {{ PYTHON_VENV }}/bin/python {{ PROJECT_ROOT }}/scripts/{{ name }}.py {{ ARGS }}

print-java-version:
    @echo {{ JAVA_VERSION }}

# Build and run the java binary with the provided arguments
[no-cd]
java +ARGS:
    just _build-image release
    just _do_java release {{ ARGS }}

# Build the java binary in release mode with ASan and run with the provided arguments
[no-cd]
java-asan +ARGS:
    just _build-image release-asan
    just _do_java release-asan {{ ARGS }}

# Build and run the java binary in debug mode with the provided arguments
[no-cd]
java-debug +ARGS:
    just _build-image debug
    just _do_java debug {{ ARGS }}

[no-cd]
_do_java JUST_TARGET +ARGS:
    docker run --rm -i $( [ -t 0 ] && echo -t ) \
        --user "$(id -u):$(id -g)" \
        -v "$(pwd):/app" \
        sj-{{ JUST_TARGET }} {{ ARGS }}
