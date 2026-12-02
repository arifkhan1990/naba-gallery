#!/bin/sh

set -eu

if [ "$(id -u)" = "0" ]; then
    mkdir -p storage/app/public storage/logs
    chown -R www-data:www-data storage
    exec gosu www-data /usr/local/bin/naba-gallery-entrypoint "$@"
fi

command="${1:-web}"

case "$command" in
    web)
        exec ./naba-gallery
        ;;
    queue)
        exec ./naba-gallery queue:work
        ;;
    scheduler)
        exec ./naba-gallery schedule:work
        ;;
    migrate)
        exec ./naba-gallery migrate --force
        ;;
    sh | /bin/sh | bash | /bin/bash)
        exec "$@"
        ;;
    *)
        exec ./naba-gallery "$@"
        ;;
esac
