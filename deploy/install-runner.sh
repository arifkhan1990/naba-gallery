#!/usr/bin/env bash
set -euo pipefail

if [[ -z "${RUNNER_TOKEN:-}" ]]; then
    echo "Set RUNNER_TOKEN to a repository runner registration token." >&2
    echo "Create one at: https://github.com/arifkhan1990/naba-gallery/settings/actions/runners/new?arch=x64&os=linux" >&2
    exit 1
fi

REPO_URL="${REPO_URL:-https://github.com/arifkhan1990/naba-gallery}"
SOURCE_RUNNER="${SOURCE_RUNNER:-$HOME/actions-runner}"
TARGET="${TARGET:-$HOME/actions-runner-naba-gallery}"
LABELS="${LABELS:-naba-gallery}"

if [[ ! -d "$TARGET" ]]; then
    cp -a "$SOURCE_RUNNER" "$TARGET"
fi

cd "$TARGET"
rm -rf .runner .credentials _work

./config.sh \
    --url "$REPO_URL" \
    --token "$RUNNER_TOKEN" \
    --labels "$LABELS" \
    --unattended \
    --replace

pkill -f "$TARGET/bin/Runner.Listener" 2>/dev/null || true
nohup ./run.sh >> runner.log 2>&1 &

if command -v crontab >/dev/null 2>&1; then
    current="$(crontab -l 2>/dev/null | grep -vF "$TARGET" || true)"
    printf '%s\n@reboot cd %s && ./run.sh >> runner.log 2>&1\n' "$current" "$TARGET" | crontab -
fi

echo "Runner configured in $TARGET and started."
echo "Check the repository's Settings → Actions → Runners page."
