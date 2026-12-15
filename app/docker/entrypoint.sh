#!/bin/sh
set -e

# A bind mount or an old volume over storage/ may lack the folders the image ships.
mkdir -p storage/app storage/logs

# Without APP_KEY, generate one on first start and keep it in the storage volume.
if [ -z "$APP_KEY" ]; then
    key_file=storage/app/.app_key
    if [ ! -s "$key_file" ]; then
        (umask 077 && ./movie-snob key:generate --show > "$key_file")
    fi
    APP_KEY=$(cat "$key_file")
    export APP_KEY
fi

./movie-snob migrate --force
exec ./movie-snob "$@"
