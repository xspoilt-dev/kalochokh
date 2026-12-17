# VPS setup

Kalochokh runs on Docker Compose with PostgreSQL and the existing Traefik proxy.
The VPS checkout is at `/root/kalochokh`. Its private `compose.override.yaml`
provides the application key, PostgreSQL credentials, and initial admin login.
Set `KALOCHOKH_TRUSTED_PROXY` under `services.web.environment` in that override
to Traefik's IP on `traefik-public` so the app preserves HTTPS in redirects.

From the checkout, run:

```sh
git pull
docker compose up -d --build
```

Compose runs migrations and creates the initial admin before starting the app.
The login page is at `https://kalochokh.com/cp/login`.
The secondary hostname requires a DNS record for `news.kalochokh.com`.
