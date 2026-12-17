# Kalochokh VPS connection

The VPS at 194.233.72.34 has Docker Compose and the existing `traefik-public` network. I installed a dedicated deployment public key on the root account and tested key based SSH. The matching private key is stored only on this computer at `C:\Users\Minhajul Islam\.ssh\kalochokh-deploy`. The VPS application key and PostgreSQL passwords were generated on the server and saved in `/root/kalochokh/.env` with private file permissions.

The application has not been deployed. The Docker image build was stopped locally. The five GitHub repository secrets are configured. DNS for the secondary domain still needs to be configured.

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

The workflow checks code, builds the image, tests a temporary PostgreSQL deployment, and transfers the image over SSH. It runs deployment only from `main` when the repository Actions variable `DEPLOY_ENABLED` is `true`. The manual workflow starts with dry run enabled.

## Domains

The configured primary domain is `kalochokh.com`. The secondary hostname `news.kalochokh.com` redirects to the primary domain. Both DNS names must reach this VPS through your existing Traefik proxy. The primary A record currently resolves through Cloudflare. I did not find a DNS record for the `news` hostname, so add it in your DNS provider before using the secondary address. Traefik should already expose HTTP and HTTPS and use the `le` certificate resolver.

## Steps remaining

1. Create a GitHub environment named `production` if it does not already exist. Restrict deployments to `main` if that control is available. Add the repository Actions variable `DEPLOY_ENABLED=true` only when ready for live deployment.
2. Add the `news.kalochokh.com` DNS record through your DNS provider. Check that both names reach Traefik.
3. Run the GitHub workflow with dry run checked first, then uncheck it for the first deployment.
4. Verify HTTPS, `/up`, `/sitemap.xml` and `/cp/login`. Provision a production administrator separately. Do not run the demo seeder.

On the VPS, deployment files live under `/root/kalochokh/releases/<commit>`. PostgreSQL and uploads use persistent Docker volumes. The deployment script creates a database dump before replacing an existing release. Keep off server backups of the database, media volume and `/root/kalochokh/.env`. Do not run `docker compose down -v` against this project.
