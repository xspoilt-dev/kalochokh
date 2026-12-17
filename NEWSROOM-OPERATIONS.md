# Newsroom operations

For GitHub Actions and the existing Traefik VPS, use [the Docker deployment guide](deploy/README.md). The standalone installation below is a separate deployment option.

## PostgreSQL production setup

The application supports PostgreSQL through `DB_CONNECTION=postgres` and `DATABASE_URL`. The local SQLite demo can remain unchanged.

For a single Linux server, `compose.postgres.yml` runs PostgreSQL 18 with a persistent volume, a health check, and a loopback-only port. For a managed database, skip Compose and use the provider's connection URL with `sslmode=verify-full` and its trusted CA configuration.

1. In a fresh deployment directory, copy `.env.production.example` to `.env` and `.env.postgres.example` to `.env.postgres`. Set the real site URL and two distinct strong passwords. Set `APP_DB_PASSWORD` and the URL-encoded password in `DATABASE_URL` to the same value. Keep both files private and out of Git.
2. Generate a production application key with `./kalochokh key:generate --show` and put it in `APP_KEY`. Keep the key stable across deployments and workers.
3. Start the database with `docker compose --env-file .env.postgres -f compose.postgres.yml up -d --wait`. The initialization script creates a separate application role that owns the database. Initialization runs only for an empty volume. Keep the database administrator password out of the app environment.
4. Build with `cargo build --release` and `npm run build:ssr`. Deploy the binary, `bootstrap/ssr/`, the Node runtime dependencies, `public/`, `resources/views/` and persistent `storage/` to the deployment directory. Run `./kalochokh migrate --force` from that directory before starting the application.
5. Start `node bootstrap/ssr/app.js` on loopback under a process manager. Run `./kalochokh serve` and `./kalochokh queue:work` under a process manager with the same environment. Schedule `./kalochokh schedule:run` every minute. Put HTTPS in front of the app and check `/up`.

The Compose connection is intended for the same host. If the application runs on another host, use a private network and verified TLS. Never expose port 5432 publicly. Do not run the development seeder in production because it creates a known demo administrator password. Provision a secure administrator before opening the site.

Back up with `pg_dump -h 127.0.0.1 -U kalochokh -Fc -f kalochokh.dump kalochokh`, using a protected password file or the password prompt. Test restoration into a separate database with `pg_restore`. Back up media and the application key separately. Avoid `docker compose down -v`, which removes the database volume.

## Search and indexing

Set APP_URL to the public HTTPS origin and INERTIA_SSR=true. Restart the renderer and application after each build. Check a published article with View Source for its headline, body, canonical link and NewsArticle JSON-LD. If the article markup is missing, check the renderer on port 13714. The client can still render the page when that process is down.

Check /robots.txt, /sitemap.xml and /news-sitemap.xml on the public domain. Verify ownership in Google Search Console and submit both sitemap URLs once. The news feed can be empty when there are no new public articles in 48 hours. Use URL Inspection and the Rich Results Test on a published article. Track indexing errors, impressions and clicks in Search Console.

## Start safely

1. In Settings, enter the public email, phone, address, footer description, copyright notice and policy links. Empty contact fields are hidden. Use actual published policy URLs.
2. In News feeds, add one authorized RSS/Atom or JSON endpoint per source and select a category. For permitted public pages, Website headings extracts linked H2/H3 headlines on the same origin. It does not fetch article bodies. Layout changes may require updating the parser. JSON accepts an array or an object with `items` or `data` containing `title` and `link`.
3. Use Import now to check a source. Imports create up to five private review leads per run, deduplicated by source URL. They do not copy article bodies, images or call AI. Existing auto-publish settings are ignored for imported leads.
4. Verify the original source, check rights and independently confirm facts before writing and publishing. A feed or scraper being accessible does not grant republication rights. Obtain permission for text and images where needed.

## BBC API example

The linked news-api-v2 project describes a `data` array with title and canonical link. If you operate an authorized instance, add its `/api/news?limit=5` endpoint as a JSON API source. The app reads the list only; it never requests full article bodies. The third-party service is not bundled or required. Check BBC terms and obtain appropriate permission before operating or using it commercially.

## Cost controls

Imports currently make zero AI requests. Keep AI keys out of source control. The existing AI writer is not invoked by the importer. For a future assisted workflow, start with an explicit editor action on independently verified notes, a small daily request/token budget, a hard provider spending limit and usage monitoring. Stop on budget exhaustion and retain the draft for manual editing. Do not use rewriting as a way to bypass copyright.

## Running background work

Run the queue worker with `cargo run -- queue:work`. Run `cargo run -- schedule:run` every minute using your operating system scheduler. The app queues active feeds every 15 minutes and publishes due scheduled articles each minute. Start with a single worker and a small set of approved sources. Review feed errors and queue failures regularly.

## Backups and recovery

Back up the database, uploaded media and deployment configuration separately. Keep encrypted copies outside the server and test restores on an isolated environment. Git stores code only.

For PostgreSQL, use `pg_dump -Fc -f backup.dump DATABASE_NAME` with credentials supplied through a secure environment or password file. Restore into a new database with `pg_restore -d RESTORE_DATABASE backup.dump`. For SQLite, stop the app and workers before copying the database and its WAL files, or use SQLite's online backup command. Back up the public storage disk and any external media storage. Keep secrets in a protected secret store and never commit .env.

Before upgrading, take a backup and verify that the restored database and media work on a separate instance. Schedule daily backups and monitor backup failures. Retain several dated copies according to your recovery needs.
