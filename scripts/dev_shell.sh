#!/usr/bin/env bash
# scripts/dev_shell.sh — opens the dev shell on a session, in your own browser. It is a tool for looking at drafts, not the product.
#
# It builds and serves the development page and session on 127.0.0.1 until you press Ctrl-C.
#
# Usage:  bash scripts/dev_shell.sh [session.json] [port]
# Default session: conformance/reference-skirt/session.json. Default port: 8765.
set -euo pipefail
ROOT=$(git rev-parse --show-toplevel)
cd "$ROOT"
exec python3 -I -B scripts/run_browser.py \
  --dev-session="${1:-conformance/reference-skirt/session.json}" --port="${2:-8765}"
