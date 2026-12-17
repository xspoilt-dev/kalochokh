#!/bin/bash
# For a disposable GitHub-hosted runner only.
set -euo pipefail
[[ ${GITHUB_ACTIONS:-} == true && ${RUNNER_ENVIRONMENT:-} == github-hosted ]]
export APP_IMAGE="kalochokh:$GITHUB_SHA" DOMAIN=ci.invalid SECONDARY_DOMAIN=news.ci.invalid
APP_KEY="base64:$(openssl rand -base64 32)"
APP_DB_PASSWORD=$(openssl rand -hex 24)
POSTGRES_PASSWORD=$(openssl rand -hex 24)
export APP_KEY APP_DB_PASSWORD POSTGRES_PASSWORD
stack() { docker compose -p kalochokh-ci -f compose.vps.yml "$@"; }
trap 'stack down -v' EXIT
docker network create traefik-public
stack up -d --wait --wait-timeout 150 postgres
stack run --rm --no-deps -T web kalochokh migrate --force
printf 'cp@ci.invalid\n%s\n' "$(openssl rand -hex 16)" |
    stack run --rm --no-deps -T web kalochokh newsroom:provision-admin
stack up -d --wait --wait-timeout 150 web worker scheduler
stack exec -T web curl -fsS http://127.0.0.1:8000/sitemap.xml | grep '<urlset'
stack exec -T web curl -fsS http://127.0.0.1:8000/cp/login | grep -q '<form'
stack exec -T web test -w /app/storage/app
stack exec -T scheduler kalochokh schedule:run --no-interaction
for service in worker scheduler; do
    test "$(docker inspect -f '{{.State.Running}}:{{.RestartCount}}' "$(stack ps -q "$service")")" = true:0
done
