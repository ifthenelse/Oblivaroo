#!/usr/bin/env bash
# Peak RSS guard: fails if the binary exceeds LIMIT_MB (default 64) after vault-init + brokers list.
# Usage: benchmarks/rss.sh <binary> [catalog-dir]   (binary may be a stub for self-tests)
set -euo pipefail
bin=${1:?usage: rss.sh <binary> [catalog-dir]}
catalog=${2:-playbooks}
limit=${LIMIT_MB:-64}
dir=$(mktemp -d); trap 'rm -rf "$dir"' EXIT
export OBLIVAROO_PASSPHRASE=bench-only-passphrase

peak_kb() { # run a command, print its peak RSS in KB (Linux ru_maxrss)
  python3 -c 'import resource,subprocess,sys
subprocess.run(sys.argv[1:],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)' "$@"
}

a=$(peak_kb "$bin" --vault "$dir/v.vault" vault-init)
b=$(peak_kb "$bin" --vault "$dir/v.vault" brokers list --catalog "$catalog")
kb=$(( a > b ? a : b ))
mb=$(( (kb + 1023) / 1024 ))
echo "peak RSS: ${mb} MB (limit ${limit} MB)"
[ "$mb" -le "$limit" ] || { echo "RSS budget exceeded" >&2; exit 1; }
