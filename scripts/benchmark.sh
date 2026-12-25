#!/usr/bin/env bash
# Compares compass-search with rg and grep on a source tree. Needs hyperfine and rg.
# Usage: scripts/benchmark.sh DIRECTORY [RESULT_DIRECTORY]
set -euo pipefail

tree=${1:?usage: scripts/benchmark.sh DIRECTORY [RESULT_DIRECTORY]}
results=$(realpath "${2:-.}")
program=$(realpath "$(dirname "$0")/../target/release/compass-search")
export LC_ALL=${BENCHMARK_LOCALE:-C.UTF-8}

cd "$tree"

# The output goes through a pipe because GNU grep stops at the first match
# when it sees that standard output is /dev/null.
compare() {
    local name=$1 options=$2 grep_options=$3 pattern=$4
    echo "## $name: $options '$pattern'"
    hyperfine --shell=none --ignore-failure --warmup 1 --min-runs 5 --output=pipe \
        --export-markdown "$results/$name.md" \
        --command-name compass-search "$program $options -- '$pattern' ." \
        --command-name 'compass-search -j1' "$program -j1 $options -- '$pattern' ." \
        --command-name rg "rg --no-config --no-require-git -n --no-heading $options -- '$pattern' ." \
        --command-name 'rg -j1' "rg --no-config --no-require-git -n --no-heading -j1 $options -- '$pattern' ." \
        --command-name grep "grep -rnI $grep_options -- '$pattern' ."
}

compare literal '-F' '-F' 'EXPORT_SYMBOL_GPL'
compare regex '' '-E' 'static\s+int\s+\w+_probe\('
compare ignore-case '-i' '-E -i' 'todo|fixme'
compare no-match '-F' '-F' 'no_such_text_anywhere'
