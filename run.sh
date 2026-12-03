#!/usr/bin/env bash
set -u

BINARY="./target/release/tokenrouter-bot"
LOG_FILE="tokenrouter-bot.log"
SESSION_NAME="tokenrouter-bot"

session_running() {
    screen -list 2>/dev/null | grep -q "[.]${SESSION_NAME}[[:space:]]"
}

build_release() {
    echo "Building the release binary"
    if ! cargo build --release; then
        echo "The build failed so fix the errors above and run ./run.sh build again"
        exit 1
    fi
}

ensure_binary() {
    if [ ! -x "$BINARY" ]; then
        build_release
    fi
}

case "${1:-run}" in
    build)
        build_release
        ;;
    run)
        ensure_binary
        "$BINARY" run
        ;;
    create)
        ensure_binary
        shift
        "$BINARY" create "${1:-1}" "${2:-2}"
        ;;
    probe)
        ensure_binary
        "$BINARY" probe
        ;;
    captcha)
        ensure_binary
        "$BINARY" captcha
        ;;
    selftest)
        ensure_binary
        "$BINARY" selftest
        ;;
    bg)
        if ! command -v screen >/dev/null 2>&1; then
            echo "screen is missing so install it or run ./run.sh run instead"
            exit 1
        fi
        if session_running; then
            echo "Session ${SESSION_NAME} is already running so attach with screen -r ${SESSION_NAME}"
            exit 0
        fi
        build_release
        screen -dmS "$SESSION_NAME" bash -c "$BINARY run 2>&1 | tee -a $LOG_FILE"
        sleep 2
        echo "Started in the background so attach with screen -r ${SESSION_NAME} and read ${LOG_FILE}"
        ;;
    screen)
        if session_running; then
            screen -r "$SESSION_NAME"
        else
            echo "No running session named ${SESSION_NAME}"
        fi
        ;;
    stop)
        if session_running; then
            screen -S "${SESSION_NAME}.${SESSION_NAME}" -X quit 2>/dev/null || screen -S "$SESSION_NAME" -X quit
            echo "Stopped ${SESSION_NAME}"
        else
            echo "No running session named ${SESSION_NAME}"
        fi
        ;;
    *)
        echo "Usage: ./run.sh [build|run|create <count>|probe|captcha|selftest|bg|screen|stop]"
        exit 1
        ;;
esac
