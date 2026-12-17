#!/bin/bash
# Run from the extracted release directory. State lives one level above releases/.
set -euo pipefail
umask 077
cd "$(dirname "$0")/.."
release=$PWD
root=$(cd ../.. && pwd)
sha=${release##*/}
[[ $sha =~ ^[a-f0-9]{40}$ && -s "$root/.env" ]] || { echo "Invalid release or missing VPS .env"; exit 1; }
exec 9>"$root/deploy.lock"
flock -n 9 || { echo "Deployment already in progress"; exit 1; }
docker network inspect traefik-public >/dev/null
export APP_IMAGE="kalochokh:$sha"
docker image inspect "$APP_IMAGE" >/dev/null
stack() {
    docker compose --env-file "$root/.env" -p kalochokh-vps -f "$1/compose.vps.yml" "${@:2}"
}
current=$(readlink -f "$root/current" || true)
stack "$release" config -q
stack "$release" up -d --no-recreate --wait --wait-timeout 150 postgres
if [[ -f "$current/compose.vps.yml" && "$current" != "$release" ]]; then
    mkdir -p "$root/backups"
    dump="$root/backups/$(date -u +%Y%m%dT%H%M%SZ).dump"
    stack "$release" exec -T postgres pg_dump -U postgres -d kalochokh -Fc > "$dump.partial"
    mv "$dump.partial" "$dump"
fi
stack "$release" run --rm --no-deps -T web kalochokh migrate --force
if [[ -s "$root/admin-bootstrap" ]]; then
    stack "$release" run --rm --no-deps -T web kalochokh newsroom:provision-admin < "$root/admin-bootstrap"
    rm -- "$root/admin-bootstrap"
fi
if stack "$release" up -d --no-deps --wait --wait-timeout 150 web worker scheduler &&
   stack "$release" exec -T web curl -fsS http://127.0.0.1:8000/sitemap.xml >/dev/null; then
    ln -sfn "$release" "$root/current"
    printf "APP_IMAGE=%s\n" "$APP_IMAGE" > "$root/release.env"
    echo "Healthy release $sha"
else
    stack "$release" ps -a || true
    if [[ -f "$current/compose.vps.yml" && "$current" != "$release" ]]; then
        echo 'Restoring previous application containers. Database migrations remain applied.'
        export APP_IMAGE="kalochokh:${current##*/}"
        stack "$current" up -d --no-deps --wait --wait-timeout 150 web worker scheduler
    fi
    exit 1
fi
