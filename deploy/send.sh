#!/bin/bash
set -euo pipefail
umask 077
: "${VPS_HOST:?}" "${VPS_USER:?}" "${VPS_KNOWN_HOSTS:?}" "${VPS_SSH_KEY:?}" "${GITHUB_SHA:?}"
[[ $GITHUB_SHA =~ ^[a-f0-9]{40}$ && $VPS_HOST =~ ^[a-zA-Z0-9][a-zA-Z0-9.-]*$ && $VPS_USER =~ ^[a-z_][a-z0-9_-]*$ ]]
tmp=$(mktemp -d)
trap 'rm -f "$tmp/key" "$tmp/hosts"; rmdir "$tmp"' EXIT
printf '%s\n' "$VPS_SSH_KEY" | tr -d '\r' > "$tmp/key"
printf '%s\n' "$VPS_KNOWN_HOSTS" > "$tmp/hosts"
unset VPS_SSH_KEY
remote() {
    ssh -T -i "$tmp/key" -p "${VPS_PORT:-22}" -o IdentitiesOnly=yes -o BatchMode=yes \
        -o ConnectTimeout=20 -o ServerAliveInterval=30 -o StrictHostKeyChecking=yes \
        -o UserKnownHostsFile="$tmp/hosts" "$VPS_USER@$VPS_HOST" "$@"
}
dir="kalochokh/releases/$GITHUB_SHA"
remote 'test -s kalochokh/.env && docker network inspect traefik-public >/dev/null && docker compose version && test "$(uname -m)" = x86_64'
tar -cf - compose.vps.yml deploy/release.sh database/postgres/init.sql | remote "umask 077; mkdir -p $dir && tar -xf - -C $dir && chmod 644 $dir/database/postgres/init.sql && chmod 755 $dir/database $dir/database/postgres"
docker save "kalochokh:$GITHUB_SHA" | gzip -1 | remote 'docker load'
remote "bash $dir/deploy/release.sh"
