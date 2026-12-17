#!/bin/bash
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
root=$(cd .. && pwd)
test -s "$root/.env"
sha=$(git rev-parse HEAD)
release="$root/releases/$sha"
if ! docker image inspect "kalochokh:$sha" >/dev/null 2>&1; then
    docker build --build-arg CARGO_BUILD_JOBS=2 -t "kalochokh:$sha" .
fi
mkdir -p "$release/deploy" "$release/database/postgres"
install -m 644 compose.vps.yml "$release/compose.vps.yml"
install -m 644 database/postgres/init.sql "$release/database/postgres/init.sql"
install -m 755 deploy/release.sh "$release/deploy/release.sh"
bash "$release/deploy/release.sh"
