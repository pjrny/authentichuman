#!/bin/sh
# Regenerate services/likeness-agent/bearer-bond/paper.pdf — the current
# edition of "Your Face Is a Bearer Bond" — from the canonical paper draft.
#
# Run this whenever the draft is updated (new version), then rebuild the
# site (cargo run --release) so dist/ picks up the new paper.pdf, and push
# on the owner's word as usual.
#
# Usage:
#   tools/build-paper-pdf.sh [path-to-draft.md] [--version N] [--version-date "D Month YYYY"]
# Extra args after the draft path are passed to build_paper_pdf.py.
#
# The PDF is rendered from styled HTML (tools/build_paper_pdf.py) printed
# by a headless Chromium found on this machine — no network, no pandoc.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
DEFAULT_DRAFT="$HOME/workspace/goals/ai-agency-offer-and-product-roadmap/files/research-paper-draft.md"
DRAFT=${1:-$DEFAULT_DRAFT}
if [ $# -gt 0 ]; then shift; fi
OUT="$ROOT/services/likeness-agent/bearer-bond/paper.pdf"

[ -f "$DRAFT" ] || { echo "draft not found: $DRAFT" >&2; exit 1; }

HTML=$(mktemp /tmp/bearer-bond-paper.XXXXXX.html)
trap 'rm -f "$HTML"' EXIT
python3 "$ROOT/tools/build_paper_pdf.py" "$DRAFT" "$@" > "$HTML"

CHROME=""
HEADLESS_FLAG="--headless=new"
for c in \
  "$HOME"/.cache/ms-playwright/chromium_headless_shell-*/chrome-headless-shell-linux64/chrome-headless-shell \
  "$(command -v chromium || true)" \
  "$(command -v chromium-browser || true)" \
  "$(command -v google-chrome || true)" \
  /opt/meta-chromium/chrome; do
  if [ -n "$c" ] && [ -x "$c" ]; then
    CHROME=$c
    case "$c" in *headless_shell*) HEADLESS_FLAG="" ;; esac
    break
  fi
done
[ -n "$CHROME" ] || { echo "no Chromium binary found" >&2; exit 1; }

# $HEADLESS_FLAG is intentionally unquoted (it may be empty).
# shellcheck disable=SC2086
"$CHROME" $HEADLESS_FLAG --disable-gpu --no-sandbox \
  --no-pdf-header-footer --print-to-pdf="$OUT" "file://$HTML"

echo "Wrote $OUT"
echo "  from:  $DRAFT"
echo "  via:   $CHROME"
