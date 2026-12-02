#!/usr/bin/env bash
set -euo pipefail

APP_DIR="${APP_DIR:-/home/naba/server/projects/naba-gallery}"
ENV_FILE="${ENV_FILE:-/home/naba/naba-gallery.env}"
IMAGE="${GALLERY_IMAGE:-ghcr.io/arifkhan1990/naba-gallery:latest}"
HEALTH_URL="${HEALTH_URL:-http://127.0.0.1:8000/up}"
ASSET_URL="${GALLERY_IMAGE_ASSET_URL:-https://github.com/arifkhan1990/naba-gallery/releases/download/image-latest/naba-gallery-image.tar.gz}"
VERSION_URL="${GALLERY_IMAGE_VERSION_URL:-https://github.com/arifkhan1990/naba-gallery/releases/download/image-latest/naba-gallery-image.sha}"
STATE_DIR="${STATE_DIR:-/home/naba/server/state}"
VERSION_FILE="$STATE_DIR/naba-gallery-image.sha"

GALLERY_IMAGE="$IMAGE"
export ENV_FILE GALLERY_IMAGE

load_image() {
    local loaded
    loaded="$(docker load -i "$1" 2>/dev/null | sed -n 's/^Loaded image: //p' | tail -n 1)" || return 1
    [[ -n "$loaded" ]] || return 1
    docker tag "$loaded" "$IMAGE"
}

mkdir -p "$STATE_DIR"
cd "$APP_DIR"

timeout 120 git fetch --prune origin || true
timeout 60 git reset --hard origin/main || true

remote_version="$(curl -fsSL --max-time 60 "$VERSION_URL" 2>/dev/null | tr -d '[:space:]' || true)"
deployed_version="$(cat "$VERSION_FILE" 2>/dev/null | tr -d '[:space:]' || true)"
downloaded=false

if [[ -z "$remote_version" ]]; then
    if docker image inspect "$IMAGE" >/dev/null 2>&1; then
        echo "$(date -u +%FT%TZ) release version unavailable; keeping the current image" >&2
    else
        remote_version="unknown-$(date -u +%s)"
    fi
fi

if [[ -n "$remote_version" && "$remote_version" != "$deployed_version" ]]; then
    archive="$STATE_DIR/naba-gallery-image-$remote_version.tar.gz"

    if [[ -f "$archive" ]] && load_image "$archive"; then
        printf '%s\n' "$remote_version" > "$VERSION_FILE"
        downloaded=true
        rm -f "$archive"
    elif timeout 1800 curl -fsSL --http1.1 --location --retry 5 --retry-delay 5 --retry-all-errors \
        --continue-at - --max-time 1700 -o "$archive" "$ASSET_URL"; then
        if load_image "$archive"; then
            printf '%s\n' "$remote_version" > "$VERSION_FILE"
            downloaded=true
            rm -f "$archive"
        else
            echo "$(date -u +%FT%TZ) image archive could not be loaded" >&2
            rm -f "$archive"
        fi
    else
        echo "$(date -u +%FT%TZ) image download incomplete; the next run resumes it" >&2
    fi
fi

container="$(docker compose --env-file "$ENV_FILE" ps -q app 2>/dev/null || true)"
current=""
if [[ -n "$container" ]]; then
    current="$(docker inspect --format '{{.Image}}' "$container" 2>/dev/null || true)"
fi

latest="$(docker image inspect --format '{{.Id}}' "$IMAGE" 2>/dev/null || true)"
if [[ -z "$latest" ]]; then
    echo "$(date -u +%FT%TZ) no gallery image is available" >&2
    exit 1
fi

if [[ "$downloaded" == false && "$current" == "$latest" ]] && curl -fsS "$HEALTH_URL" >/dev/null 2>&1; then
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
