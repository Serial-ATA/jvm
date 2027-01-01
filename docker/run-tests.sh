#!/bin/sh
set -u

: "${TEST:?Environment variable TEST is required.}"

RESULTS_DIR="${RESULTS_DIR:-/results}"

make --no-print-directory -r -R -I make/common/ -f make/RunTestsPrebuilt.gmk \
    test-prebuilt-with-exit-code \
    JDK_IMAGE_DIR=/opt/java \
    JDK_FOR_COMPILE=/opt/jdk \
    BOOT_JDK=/opt/jdk \
    JT_HOME=/opt/jtreg \
    TEST_IMAGE_DIR=/opt/test-image \
    JTREG='TEST_MODE=othervm' \
    TEST="${TEST}"
EXIT_CODE=$?

if [ -d "${RESULTS_DIR}" ]; then
    for dir in test-results test-support; do
        src="/src/build/run-test-prebuilt/${dir}"
        if [ -d "${src}" ]; then
            mkdir -p "${RESULTS_DIR}/${dir}"
            for entry in "${src}"/*; do
                [ -e "${entry}" ] || continue
                name=$(basename "${entry}")
                rm -rf "${RESULTS_DIR}/${dir}/${name}"
                cp -a "${entry}" "${RESULTS_DIR}/${dir}/${name}"
            done
        fi
    done

    if [ -n "${HOST_UID:-}" ] && [ -n "${HOST_GID:-}" ]; then
        chown -R "${HOST_UID}:${HOST_GID}" "${RESULTS_DIR}"
    fi
fi

exit "${EXIT_CODE}"
