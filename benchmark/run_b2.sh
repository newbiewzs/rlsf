#!/usr/bin/env bash

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BASE="$ROOT/../rlsf-baseline"
BENCH="$ROOT/benchmark"
RESULT="$BENCH/results"

mkdir -p "$RESULT"

if [ ! -d "$BASE" ]; then
    git -C "$ROOT" worktree add --detach "$BASE" fb850f0
fi

if [ "$(git -C "$BASE" rev-parse HEAD)" != "$(git -C "$ROOT" rev-parse fb850f0)" ]; then
    echo "Baseline commit mismatch"
    exit 1
fi

git -C "$BASE" diff --quiet HEAD -- crates/rlsf/src || {
    echo "Baseline source has been modified"
    exit 1
}

mkdir -p "$BASE/crates/rlsf/examples"
mkdir -p "$ROOT/crates/rlsf/examples"

ORIGINAL="$BASE/crates/rlsf/examples/tlsf_b2.rs"
MODIFIED="$ROOT/crates/rlsf/examples/tlsf_b2.rs"

if [ -e "$ORIGINAL" ] || [ -e "$MODIFIED" ]; then
    echo "Temporary benchmark source already exists"
    exit 1
fi

cleanup(){
    rm -f "$ORIGINAL" "$MODIFIED"
}

trap cleanup EXIT

{
    cat "$BENCH/common.rs"
    echo
    cat "$BENCH/mixed.rs"
    echo
    cat "$BENCH/original.rs"
} > "$ORIGINAL"

{
    cat "$BENCH/common.rs"
    echo
    cat "$BENCH/mixed.rs"
    echo
    cat "$BENCH/modified.rs"
} > "$MODIFIED"

export RUSTFLAGS="${RUSTFLAGS:-} --cfg bench_b2"

echo "Building original..."

(
    cd "$BASE"
    cargo build --release -p rlsf --example tlsf_b2
)

echo "Building modified..."

(
    cd "$ROOT"
    cargo build --release -p rlsf --example tlsf_b2
)

echo "Running original..."

(
    cd "$BASE"
    cargo run --quiet --release -p rlsf --example tlsf_b2
) > "$RESULT/b2_original.csv"

echo "Running modified..."

(
    cd "$ROOT"
    cargo run --quiet --release -p rlsf --example tlsf_b2
) > "$RESULT/b2_modified.csv"

echo "version,workload,count,median_ns,mean_ns,min_ns,max_ns,stddev_ns,mops,failures,warmup_failures,checksum" \
> "$RESULT/mixed.csv"

cat "$RESULT/b2_original.csv" "$RESULT/b2_modified.csv" \
>> "$RESULT/mixed.csv"

echo "Benchmark completed"
echo "Results saved to $RESULT/mixed.csv"

wc -l "$RESULT/mixed.csv"