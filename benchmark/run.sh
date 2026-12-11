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

ORIGINAL="$BASE/crates/rlsf/examples/tlsf_b1.rs"
MODIFIED="$ROOT/crates/rlsf/examples/tlsf_b1.rs"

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
    cat "$BENCH/original.rs"
} > "$ORIGINAL"

{
    cat "$BENCH/common.rs"
    echo
    cat "$BENCH/modified.rs"
} > "$MODIFIED"

echo "Building original..."

(
    cd "$BASE"
    cargo build --release -p rlsf --example tlsf_b1
)

echo "Building modified..."

(
    cd "$ROOT"
    cargo build --release -p rlsf --example tlsf_b1
)

echo "Running original..."

(
    cd "$BASE"
    cargo run --quiet --release -p rlsf --example tlsf_b1
) > "$RESULT/original.csv"

echo "Running modified..."

(
    cd "$ROOT"
    cargo run --quiet --release -p rlsf --example tlsf_b1
) > "$RESULT/modified.csv"

echo "version,size,median_ns,mean_ns,min_ns,max_ns,mops,checksum" \
> "$RESULT/fixed_size.csv"

cat "$RESULT/original.csv" "$RESULT/modified.csv" \
>> "$RESULT/fixed_size.csv"

echo "Benchmark completed"
echo "Results saved to $RESULT/fixed_size.csv"

wc -l "$RESULT/fixed_size.csv"