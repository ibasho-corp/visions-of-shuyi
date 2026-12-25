#!/usr/bin/env bash
# Tells the engine whether the game is green on one of its commits: the
# commit status `visions-of-shuyi` there, red included (tickets 1426 and
# 1766, ADR-0148). The engine's release check reads that context (`cargo
# xtask game-green`, engine#3551); rename it on both sides or not at all.
#
# Used by ci.yml's `engine-status` job, for what `main` builds on, and by
# engine-report.yml, for the commit it was started with.
#
# Env: ENGINE_COMMIT (empty: what the root Cargo.toml here builds on, a
# patch's commit or a release's tag), RESULT (the checks' result), SHA (the
# game's commit), RUN_URL, STATUS_TOKEN (may set statuses on the engine),
# GH_TOKEN (reads the engine), MUST_REPORT (`true`: not reporting fails the
# job. Otherwise it is a warning, so it never turns main red).
set -euo pipefail

engine=ibasho-corp/shuyi-engine

unreported() {
  if [ "${MUST_REPORT:-}" = true ]; then
    echo "::error::$1"
    exit 1
  fi
  echo "::warning::$1"
  exit 0
}
one_line() { printf '%s' "$1" | tr '\n' ' '; }

if [ -z "${STATUS_TOKEN:-}" ]; then
  unreported "No ENGINE_STATUS_TOKEN in the engine-status environment; the engine is not told (ticket 1426's setup)."
fi

commit=${ENGINE_COMMIT:-}
if [ -z "$commit" ]; then
  # `cargo xtask engine-pin` writes both lines, and its --check holds them.
  commit=$(sed -nE 's/^shuyi = \{ git = .*rev = "([0-9a-f]{40})".*/\1/p' Cargo.toml)
fi
if [ -z "$commit" ]; then
  version=$(sed -nE 's/^shuyi = \{ version = "=([0-9.]+)".*/\1/p' Cargo.toml)
  if [ -z "$version" ]; then
    unreported "Cargo.toml names neither a release nor a commit of the engine."
  fi
  if ! commit=$(gh api "repos/$engine/commits/v$version" --jq .sha 2>&1); then
    unreported "Could not read the engine's tag v$version: $(one_line "$commit")"
  fi
fi
if ! [[ "$commit" =~ ^[0-9a-f]{40}$ ]]; then
  unreported "Not a full engine commit: $(one_line "$commit")"
fi

if [ "$RESULT" = success ]; then
  state=success
  words=green
else
  state=failure
  words="red ($RESULT)"
fi
description="visions-of-shuyi ${SHA:0:12} on main is $words with this commit"
if out=$(GH_TOKEN="$STATUS_TOKEN" gh api --method POST "repos/$engine/statuses/$commit" \
    -f state="$state" -f context=visions-of-shuyi \
    -f target_url="$RUN_URL" -f description="$description" 2>&1); then
  echo "Set visions-of-shuyi: $state on $engine@$commit ($description)"
else
  unreported "Could not set the status on $engine@$commit: $(one_line "$out"). If the token expired, make a new one as ticket 1426's setup says and replace the secret in the engine-status environment."
fi
