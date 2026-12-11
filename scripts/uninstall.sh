#!/usr/bin/env bash
# Removes Shopping completely: quits the app, deletes /Applications/Shopping.app
# and everything in ~/.shopping (lists, database, settings) plus the caches
# macOS keeps for it. This repository and MySQL itself are never touched.
#
# Usage: ./scripts/uninstall.sh [--yes]
set -euo pipefail

exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/maintenance.sh" uninstall "$@"
