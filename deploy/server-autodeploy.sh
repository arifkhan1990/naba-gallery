#!/usr/bin/env bash
set -euo pipefail

APP_DIR="${APP_DIR:-/home/naba/server/projects/naba-gallery}"
ENV_FILE="${ENV_FILE:-/home/naba/naba-gallery.env}"
IMAGE="${GALLERY_IMAGE:-ghcr.io/arifkhan1990/naba-gallery:latest}"
HEALTH_URL="${HEALTH_URL:-http://127.0.0.1:8000/up}"

GALLERY_IMAGE="$IMAGE"
export ENV_FILE GALLERY_IMAGE

cd "$APP_DIR"

timeout 120 git fetch --prune origin || true
timeout 60 git reset --hard origin/main || true

if ! timeout 1800 docker pull --platform linux/amd64 "$IMAGE"; then
    echo "$(date -u +%FT%TZ) image pull failed; keeping the current image" >&2
fi

container="$(docker compose --env-file "$ENV_FILE" ps -q app 2>/dev/null || true)"
current=""
if [[ -n "$container" ]]; then
    current="$(docker inspect --format '{{.Image}}' "$container" 2>/dev/null || true)"
fi
latest="$(docker image inspect --format '{{.Id}}' "$IMAGE")"

if [[ "$current" == "$latest" ]] && curl -fsS "$HEALTH_URL" >/dev/null 2>&1; then
    echo "$(date -u +%FT%TZ) image unchanged; healthy"
    exit 0
fi

GALLERY_IMAGE="$IMAGE" timeout 300 docker compose --env-file "$ENV_FILE" up -d --no-build --remove-orphans
docker compose --env-file "$ENV_FILE" ps

for _ in $(seq 1 45); do
    if curl -fsS "$HEALTH_URL" >/dev/null 2>&1; then
        echo "$(date -u +%FT%TZ) deployed $IMAGE"
        exit 0
    fi

    sleep 2
done

echo "$(date -u +%FT%TZ) health check failed for $IMAGE" >&2
docker compose --env-file "$ENV_FILE" logs --tail=120 app >&2 || true
exit 1
