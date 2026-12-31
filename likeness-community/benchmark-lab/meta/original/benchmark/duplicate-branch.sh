#!/usr/bin/env sh
# Duplicate community-likeness into the benchmark branch and apply the overlay.
# Usage: duplicate-branch.sh /path/to/authentichuman /path/to/overlay [--push]
set -eu
REPO="${1:?repo path required}"
OVERLAY="${2:?overlay path required}"
BRANCH="benchmark/community-likeness-rattle-blood"

cd "$REPO"
test -z "$(git status --porcelain)" || { echo "working tree not clean; stopping" >&2; exit 1; }
git fetch origin community-likeness
if git show-ref --verify --quiet "refs/heads/$BRANCH"; then
  echo "branch $BRANCH already exists locally; stopping" >&2; exit 1
fi
git switch -c "$BRANCH" origin/community-likeness
cp -R "$OVERLAY"/. .
mkdir -p .github/workflows
cp benchmark/benchmark-community-likeness.workflow.yml .github/workflows/benchmark-community-likeness.yml
python3 benchmark/run_benchmark.py --root .
git add README-BENCHMARK.md BENCHMARK.md benchmark blood rattle \
  .github/workflows/benchmark-community-likeness.yml
git commit -m "Add Blood + Rattle benchmark build of community-likeness"
echo "Committed on $BRANCH. Push with:"
echo "  git push -u origin $BRANCH"
if [ "${3:-}" = "--push" ]; then
  git push -u origin "$BRANCH"
fi
