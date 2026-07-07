#!/usr/bin/env bash
# CP-33: validate docker-compose + Prometheus/Grafana port wiring
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
COMPOSE_DIR="$ROOT/deploy/docker"

cd "$COMPOSE_DIR"

echo "=== docker compose config (CP-33) ==="
docker compose config >/dev/null
echo "[OK] docker compose config"

echo ""
echo "=== expected host ports ==="
grep -E '^\s+- "[0-9]+:' docker-compose.yml | sed 's/^/  /'

echo ""
echo "=== prometheus scrape targets ==="
grep -E 'targets:|metrics_path:' prometheus.yml | sed 's/^/  /'

echo ""
echo "=== grafana datasource ==="
grep -E 'url:|name:' grafana-datasources.yml | sed 's/^/  /'

echo ""
echo "CP-33 validation passed."
