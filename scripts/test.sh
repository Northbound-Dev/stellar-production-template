#!/bin/bash
set -euo pipefail

echo "Stellar Production Template - Test Script"
echo "========================================"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

cd "$ROOT_DIR/contracts"
echo "Running contract tests..."
cargo test --locked
stellar contract build --locked

echo ""
cd "$ROOT_DIR/frontend"
echo "Building the frontend..."
if [ -d node_modules ]; then
  npm run build
else
  echo "Frontend dependencies are not installed. Run 'npm ci --prefix frontend' from the repository root." >&2
  exit 1
fi

echo ""
echo "All checks passed."
