# Newsroom operations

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
