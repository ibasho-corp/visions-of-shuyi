#!/usr/bin/env bash
# Installs the Rust rust-toolchain.toml pins, with its components and
# targets, and tries again when rustup fails, waiting longer each time:
# 15, 30, then 60 seconds, 405 seconds in all over nine tries, so a job
# outlasts a runner that loses its network for a few minutes (ticket 1543,
# after the engine's own script, engine ticket 4231).
#
# rustup fetches the channel's manifest and its `.sha256` once, with no
# retry and no setting for one, and retries a component's download with no
# wait between tries (`RUSTUP_MAX_RETRIES`): no environment variable rides
# out a blip, so this does.
#
# Usage:
#   bash scripts/install-rust.sh                   the pinned Rust
#   bash scripts/install-rust.sh <rustup command>  another download, e.g.
#     `target add thumbv7em-none-eabihf` or `component add llvm-tools-preview`
#
# `cargo xtask` test `every_rustup_download_in_ci_retries` (ci_rules.rs)
# fails a `rustup` download in `.github/` that doesn't go through this.

set -uo pipefail

if [ "$#" -eq 0 ]; then
  # rustup 1.28 and later read rust-toolchain.toml with no argument.
  set -- toolchain install
fi

waits=(15 30 60 60 60 60 60 60)
try=1
until rustup "$@"; do
  if [ "$try" -gt "${#waits[@]}" ]; then
    echo "::error::rustup $* failed $try times over $((15 + 30 + 60 * 6)) seconds" >&2
    exit 1
  fi
  wait=${waits[$((try - 1))]}
  echo "::warning::rustup $* failed (try $try); trying again in $wait seconds" >&2
  sleep "$wait"
  try=$((try + 1))
done
if [ "$#" -eq 2 ] && [ "$1 $2" = "toolchain install" ]; then
  rustup show active-toolchain
fi
