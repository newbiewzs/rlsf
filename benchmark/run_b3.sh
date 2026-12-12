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

TEMP="$(mktemp -d)"

cleanup(){
    rm -rf "$TEMP"
}

trap cleanup EXIT

ORIGINAL="$TEMP/original"
MODIFIED="$TEMP/modified"

mkdir -p "$ORIGINAL"
mkdir -p "$MODIFIED"

echo "Preparing source copies..."

git -C "$BASE" archive HEAD | tar -x -C "$ORIGINAL"
git -C "$ROOT" archive HEAD | tar -x -C "$MODIFIED"

cp -r "$ROOT/crates/rlsf/src/." \
    "$MODIFIED/crates/rlsf/src/"

prepare_source(){
    local dir="$1"
    local stats="$2"
    local entry="$3"

    local src="$dir/crates/rlsf/src"
    local example="$dir/crates/rlsf/examples"

    mkdir -p "$example"

    echo >> "$src/tlsf.rs"
    cat "$BENCH/$stats" >> "$src/tlsf.rs"

    echo >> "$src/lib.rs"
    echo 'pub use self::tlsf::FragmentStats;' >> "$src/lib.rs"

    {
        sed '/^#\[inline(never)\]/,$d' "$BENCH/common.rs" \
            | sed '/^#\[cfg(not(bench_b2))\]/d'

        echo

        sed '/^#\[inline(never)\]/,$d' "$BENCH/mixed.rs"

        echo

        cat "$BENCH/fragmentation.rs"

        echo

        cat "$BENCH/$entry"
    } > "$example/tlsf_b3.rs"
}

prepare_source "$ORIGINAL" "stats_original.rs" "original.rs"
prepare_source "$MODIFIED" "stats_modified.rs" "modified.rs"

echo "Building original..."

(
    cd "$ORIGINAL"
    cargo build --release --locked -p rlsf --example tlsf_b3
)

echo "Building modified..."

(
    cd "$MODIFIED"
    cargo build --release --locked -p rlsf --example tlsf_b3
)

echo "Running original..."

(
    cd "$ORIGINAL"
    cargo run --quiet --release --locked -p rlsf --example tlsf_b3
) > "$RESULT/b3_original.csv"

echo "Running modified..."

(
    cd "$MODIFIED"
    cargo run --quiet --release --locked -p rlsf --example tlsf_b3
) > "$RESULT/b3_modified.csv"

echo "version,workload,metadata,initial_free,requested,occupied,free_total,largest_free,free_count,internal_frag,external_frag,overhead,utilization,failures,warmup_failures,samples" \
> "$RESULT/fragmentation.csv"

cat "$RESULT/b3_original.csv" "$RESULT/b3_modified.csv" \
>> "$RESULT/fragmentation.csv"

echo "B3 completed"
echo "Results saved to $RESULT/fragmentation.csv"

wc -l "$RESULT/fragmentation.csv"