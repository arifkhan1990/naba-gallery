#!/bin/sh

set -eu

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
