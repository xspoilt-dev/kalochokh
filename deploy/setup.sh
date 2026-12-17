#!/bin/bash
# Run once as the deployment user on the Linux VPS.
set -euo pipefail
umask 077
domain=${1:?Usage: bash setup.sh example.com news.example.com}
secondary=${2:?Provide secondary domain}
[[ $domain =~ ^[a-z0-9][a-z0-9.-]*\.[a-z]{2,}$ && $secondary =~ ^[a-z0-9][a-z0-9.-]*\.[a-z]{2,}$ ]] || { echo 'Supply a bare lowercase hostname'; exit 1; }
[[ $(uname -m) == x86_64 ]] || { echo 'This workflow builds for x86_64'; exit 1; }
for cmd in openssl flock tar ssh-keygen; do command -v "$cmd" >/dev/null; done
docker compose version
docker network inspect traefik-public >/dev/null
mkdir -p "$HOME/kalochokh" "$HOME/.ssh"
chmod 700 "$HOME/kalochokh" "$HOME/.ssh"
cd "$HOME/kalochokh"
if [[ ! -e .env ]]; then
    key=$(openssl rand -base64 32)
    admin=$(openssl rand -hex 32)
    app=$(openssl rand -hex 32)
    (set -C; printf 'DOMAIN=%s\nSECONDARY_DOMAIN=%s\nAPP_KEY=base64:%s\nPOSTGRES_PASSWORD=%s\nAPP_DB_PASSWORD=%s\n' "$domain" "$secondary" "$key" "$admin" "$app" > .env)
else
    grep -Fxq "DOMAIN=$domain" .env && grep -Fxq "SECONDARY_DOMAIN=$secondary" .env || { echo 'Existing .env has a different domain. Review it manually.'; exit 1; }
fi
chmod 600 .env
read -r -p "Paste the GitHub Actions PUBLIC key (ssh-ed25519 ...): " pub
[[ $pub == "ssh-ed25519 "* ]] && ssh-keygen -lf - <<< "$pub" || { echo 'Expected a public Ed25519 key'; exit 1; }
auth="$HOME/.ssh/authorized_keys"
touch "$auth"
chmod 600 "$auth"
grep -Fqx "restrict $pub" "$auth" || printf '\nrestrict %s\n' "$pub" >> "$auth"
echo "Ready for $domain. Back up $HOME/kalochokh/.env securely."
echo "Server host key for VPS_KNOWN_HOSTS (prefix with the SSH hostname or IP):"
cut -d ' ' -f 1,2 /etc/ssh/ssh_host_ed25519_key.pub
