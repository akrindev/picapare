#!/usr/bin/env bash
set -euo pipefail

mkdir -p /app/storage/app /app/storage/app/public /app/storage/logs

if [ "$#" -eq 1 ] && [ "$1" = "/app/picabooth-compare" ]; then
    /app/picabooth-compare migrate --force
fi

exec "$@"
