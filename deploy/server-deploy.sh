#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

ENV_FILE="${ENV_FILE:-.env.production}"
HEALTH_URL="${HEALTH_URL:-http://127.0.0.1:8000/up}"

export ENV_FILE

if [[ ! -f "$ENV_FILE" ]]; then
    echo "Missing production environment file: $ENV_FILE" >&2
    exit 1
fi

echo "Deploying from $(pwd)"
echo "Using environment file: $ENV_FILE"

if [[ -n "${GALLERY_IMAGE:-}" ]]; then
    echo "Pulling image: $GALLERY_IMAGE"
    docker pull "$GALLERY_IMAGE"
    docker compose --env-file "$ENV_FILE" up -d --no-build --remove-orphans
else
    docker compose --env-file "$ENV_FILE" up -d --build --remove-orphans
fi

docker compose --env-file "$ENV_FILE" ps

echo "Waiting for $HEALTH_URL ..."

for _ in $(seq 1 45); do
    if curl -fsS "$HEALTH_URL" >/dev/null 2>&1; then
        echo "Deployment is healthy."
        exit 0
    fi

    sleep 2
done

echo "Health check failed; recent logs:" >&2
docker compose --env-file "$ENV_FILE" logs --tail=120 app >&2 || true
exit 1
