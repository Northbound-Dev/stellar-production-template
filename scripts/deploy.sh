#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "Usage: $0 <stellar-network> <stellar-cli-identity>" >&2
  exit 2
fi

network=$1
identity=$2
root_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
if ! command -v stellar >/dev/null; then
  echo "Install the Stellar CLI before deploying." >&2
  exit 1
fi

admin=$(stellar keys address "$identity")
cd "$root_dir/contracts"
stellar contract build --locked >&2
stellar contract deploy \
  --wasm target/wasm32v1-none/release/stellar_contracts.wasm \
  --source-account "$identity" \
  --network "$network" \
  -- --admin "$admin"
