# Kalochokh VPS connection

The VPS at 194.233.72.34 has Docker Compose and the existing `traefik-public` network. I installed a dedicated deployment public key on the root account and tested key based SSH. The matching private key is stored only on this computer at `C:\Users\Minhajul Islam\.ssh\kalochokh-deploy`. The VPS application key and PostgreSQL passwords were generated on the server and saved in `/root/kalochokh/.env` with private file permissions.

The five GitHub repository secrets connect the release workflow to the VPS.

## Values to save in GitHub

The five secrets are saved as repository secrets in `xspoilt-dev/kalochokh`. The workflow can read repository secrets from its `production` job.

| Secret | Value |
| --- | --- |
| `VPS_HOST` | `194.233.72.34` |
| `VPS_USER` | `root` |
| `VPS_PORT` | `22` |
| `VPS_KNOWN_HOSTS` | `194.233.72.34 ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAICdWCUj+kvoS8CdzIPGLhqRnfT9idNlzjSL67Nw/SeiZ` |
| `VPS_SSH_KEY` | Entire contents of `C:\Users\Minhajul Islam\.ssh\kalochokh-deploy`, including the BEGIN and END lines |

Never put the private key or `/root/kalochokh/.env` in the repository. Keep a protected backup of both. The SSH key has no passphrase because GitHub Actions uses it without an interactive prompt.

From the VPS checkout at `/root/kalochokh/source`, run `bash deploy/up.sh` to build and start Kalochokh. Pull requests run Rust and frontend checks. GitHub Actions also supports optional manual releases and starts with dry run selected.

## Domains

The configured primary domain is `kalochokh.com`. The secondary hostname `news.kalochokh.com` redirects to the primary domain. Both DNS names must reach this VPS through your existing Traefik proxy. The primary A record currently resolves through Cloudflare. I did not find a DNS record for the `news` hostname, so add it in your DNS provider before using the secondary address. Traefik should already expose HTTP and HTTPS and use the `le` certificate resolver.

## Steps remaining

1. Add the `news.kalochokh.com` DNS record through your DNS provider. Check that both names reach Traefik.
2. To provision the first admin, put the email and initial password on separate lines in `/root/kalochokh/admin-bootstrap` with permissions `0600`. After migrations, the release reads this file through standard input and removes it after successful provisioning.
3. Verify HTTPS, `/up`, `/sitemap.xml` and `/cp/login`.

On the VPS, deployment files live under `/root/kalochokh/releases/<commit>`. PostgreSQL and uploads use persistent Docker volumes. The deployment script creates a database dump before replacing an existing release. Keep off server backups of the database, media volume and `/root/kalochokh/.env`. Do not run `docker compose down -v` against this project.
