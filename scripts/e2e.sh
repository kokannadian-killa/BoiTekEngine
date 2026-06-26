#!/bin/bash
# BIOTEKENGINE E2E Verification Script (CP-28 Skeleton)
# This script runs the standard verification suite for the OMEGA integration.

set -e

echo "Starting BIOTEKENGINE E2E Verification..."

# 1. Build check
echo "Running cargo build --release..."
cargo build --release

# 2. Init check
if [ -f "config/scope.example.txt" ]; then
    echo "Verifying init with scope.example.txt..."
    cargo run -- init config/scope.example.txt
else
    echo "Skipping init (config/scope.example.txt not found)."
fi

# 3. CLI command checks
echo "Verifying CLI commands..."
cargo run -- model list
cargo run -- lab list

# 4. GUI/WS check (smoke test)
echo "Starting GUI smoke test (Ctrl+C to stop)..."
# In a real E2E, we might use a timeout or check for port availability
# cargo run -- gui &
# sleep 5
# curl -I http://localhost:8080
# kill $!

echo "E2E Verification Skeleton Complete."
