#!/bin/bash
# publish-public.sh - sync canonical to the public GitHub mirror, safely.
#
# This script is the ONLY supported way to publish the public mirror.
# It exists because manual rsync + git add -A once leaked internal docs:
# exclusions were written down wrong and nothing verified the result.
#
# What it does:
#   1. rsyncs canonical into the mirror working tree with the exclusion list below
#   2. verifies every tracked path against an explicit ALLOWLIST pattern set
#   3. refuses to commit or push if anything unexpected appears
#   4. commits with Network Optional authorship and pushes
#
# Usage: sh scripts/publish-public.sh "commit message"

set -e
CANONICAL="$(cd "$(dirname "$0")/.." && pwd)"
MIRROR="$(dirname "$CANONICAL")/QuietHealth-public"
MESSAGE="${1:-Sync the public snapshot from canonical}"

if [ ! -d "$MIRROR/.git" ]; then
  echo "ERROR: mirror clone not found at $MIRROR" >&2
  exit 1
fi

# --- Exclusions: internal-only paths. Exact names, no guessing. ---
rsync -a --delete \
  --exclude .git \
  --exclude target \
  --exclude AGENTS.md \
  --exclude SESSIONS.md \
  --exclude dist \
  --exclude app/tools \
  --exclude .devin \
  --exclude site \
  --exclude archive \
  --exclude Temp_Examples \
  --exclude data \
  --exclude logs \
  --exclude docs/building-quiethealth-notes.txt \
  --exclude docs/debian-setup.md \
  --exclude docs/DESIGN.md \
  --exclude docs/fdc-data.md \
  --exclude docs/glp1_quotes.csv \
  --exclude docs/where-quiethealth-stands-out.md \
  "$CANONICAL/" "$MIRROR/"

# --- Allowlist verification: every file rsync copied must match one of these. ---
UNEXPECTED=$(cd "$MIRROR" && find . -type f -not -path './.git/*' \
  | grep -v -E '^\./(app/[^/]+|\.github/[^/]+|scripts/[^/]+|\.gitignore|CHANGELOG\.md|CONTRIBUTING\.md|LICENSE|README\.md|SECURITY\.md|docs/(screenshots/[^/]+|build-linux\.md))' || true)

if [ -n "$UNEXPECTED" ]; then
  echo "ERROR: unexpected files would be published:" >&2
  echo "$UNEXPECTED" >&2
  echo "Refusing to commit. Fix the exclusion list or the allowlist deliberately." >&2
  exit 1
fi

# --- Space-in-filename guard: project convention forbids them. ---
SPACED=$(cd "$MIRROR" && find . -type f -not -path './.git/*' -name '* *' || true)
if [ -n "$SPACED" ]; then
  echo "ERROR: filenames with spaces violate the project convention:" >&2
  echo "$SPACED" >&2
  exit 1
fi

cd "$MIRROR"
if [ -z "$(git status --short)" ]; then
  echo "Mirror already up to date, nothing to publish."
  exit 0
fi

# Never use git add -A blindly anywhere else. Here it is safe ONLY because
# the allowlist above already verified every file in the tree.
git add -A
git -c user.name="Network Optional" -c user.email="dennis@networkoptional.com" \
  commit -m "$MESSAGE"
git push origin main
echo "Published: $(git rev-parse --short HEAD)"
