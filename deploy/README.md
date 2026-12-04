# Deploying Naba Gallery

The included Docker setup runs four roles from one image:

| Service | Command | Purpose |
| --- | --- | --- |
| `app` | `web` | HTTP server on port 8000 |
| `queue` | `queue` | Image imports and queued work |
| `scheduler` | `scheduler` | `schedule:work` for the running gallery sync |
| `migrate` | `migrate` | One-shot migrations on deploy |

Postgres 17 and a shared gallery volume are included. Caddy is optional for automatic HTTPS.

## 1. Prepare the environment

```sh
cp .env.production.example .env.production
```

Edit `.env.production` and set at least:

- `APP_URL=https://naba-gallery.nabasolution.tech`
- `APP_DOMAIN=naba-gallery.nabasolution.tech`
- `POSTGRES_PASSWORD` and the matching password in `DATABASE_URL`
- `ADMIN_EMAIL` and `ADMIN_PASSWORD`
- `GALLERY_DISK` (`public` for the local volume, `s3` for object storage)

Generate an application key:

```sh
openssl rand -base64 32
```

Set it in `.env.production` as `APP_KEY=base64:<output>`. You can also try the app's command:

```sh
docker compose --env-file .env.production run --rm --no-deps app key:generate --show
```

## 2. Build and start

```sh
docker compose --env-file .env.production up -d --build
```

The `migrate` service runs first, then `app`, `queue`, and `scheduler` start. The app is available at `http://SERVER:8000`; production traffic reaches **https://naba-gallery.nabasolution.tech** through the shared `srv-edge` proxy network and Cloudflare Tunnel.

Check the logs:

```sh
docker compose --env-file .env.production logs -f app
docker compose --env-file .env.production ps
```

## 3. HTTPS and the public host

Production uses the shared Naba edge: the app joins the external `srv-edge` Docker network as `srv-naba-gallery`, and the central Caddy instance proxies `naba-gallery.nabasolution.tech` to `srv-naba-gallery:8000`. Install `deploy/srv-site.caddy` as `/home/naba/server/core/caddy/sites/naba-gallery.caddy` and reload the central Caddy. Cloudflare Tunnel and wildcard DNS terminate TLS.

The bundled Caddy profile is only for a standalone host where ports 80/443 are public:

```sh
docker compose --env-file .env.production --profile https up -d
```

It uses `APP_DOMAIN` and requests certificates automatically.

## 4. Merchandise and partner callbacks

The production domain is used for provider callbacks and signed print files. Configure:

```ini
MERCH_GELATO_API_KEY=
MERCH_GELATO_BASE_URL=https://order.gelatoapis.com/v4
MERCH_PRINTFUL_API_KEY=
MERCH_PRINTFUL_BASE_URL=https://api.printful.com
MERCH_WEBHOOK_SECRET=<random-long-secret>
```

Partner webhooks:

```text
https://naba-gallery.nabasolution.tech/webhooks/merch/gelato?token=<secret>
https://naba-gallery.nabasolution.tech/webhooks/merch/printful?token=<secret>
```

Payment and OAuth callbacks on the same host must be reachable from the provider:

```text
https://naba-gallery.nabasolution.tech/payments/bkash/callback
https://naba-gallery.nabasolution.tech/payments/sslcommerz/{success,fail,cancel,ipn}
https://naba-gallery.nabasolution.tech/payments/stripe/return
https://naba-gallery.nabasolution.tech/payments/stripe/webhook
```

Set each variant's Gelato product UID or Printful numeric variant id in **Admin → Merch products → Variants** before enabling global checkout.

## 5. Object storage and CDN

Set these in `.env.production`:

```ini
GALLERY_DISK=s3
GALLERY_CDN_URL=https://images.example.com
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-central-1
AWS_BUCKET=naba-gallery
```

`GALLERY_CDN_URL` is optional. When it is set, public `/images/...` requests redirect to it. Without a CDN, the app streams files from S3 itself, so a public bucket or CDN is recommended for production traffic.

Copy images that already exist on the local public disk to the new gallery disk:

```sh
docker compose --env-file .env.production run --rm app gallery:storage:sync
```

New imports write directly to the configured disk. The `gallery_storage` volume is only used when `GALLERY_DISK=public`.

Existing archives also need their responsive WebP variants once. The command is idempotent and can be rerun after a rollback:

```sh
docker compose --env-file .env.production run --rm app gallery:images:optimize
```

Run it before switching traffic to a release that uses the new responsive image URLs. New imports and uploads generate the variants automatically.

Existing archives also need visual fingerprints once. The dedupe command fills any missing fingerprints and removes duplicate photographs, keeping the best copy. Preview it, then run it:

```sh
docker compose --env-file .env.production run --rm app gallery:images:dedupe --dry-run
docker compose --env-file .env.production run --rm app gallery:images:dedupe
```

New imports and uploads write fingerprints automatically, so the cleanup is only needed for rows created before this release.

## 6. Scheduled imports

The scheduler runs `SyncGallery` every 30 minutes:

```ini
GALLERY_AUTO_IMPORT=true
GALLERY_AUTO_IMPORT_COUNT=40
GALLERY_MAX_PHOTOS=2500
GALLERY_SYNC_SOURCES=picsum,openverse,wikimedia,cleveland,met,nasa,flickr,mastodon
GALLERY_SYNC_QUERIES=
GALLERY_SYNC_QUERY=
GALLERY_FLICKR_KEY=
GALLERY_MASTODON_INSTANCE=mastodon.social
GALLERY_MIN_LONGEST_SIDE=1600
GALLERY_MIN_UPLOAD_LONGEST_SIDE=1200
```

- `GALLERY_AUTO_IMPORT_COUNT` is split across the configured sources.
- `GALLERY_MAX_PHOTOS` stops the importer once the archive is that large.
- `GALLERY_SYNC_SOURCES` accepts `picsum`, `openverse`, `wikimedia`, `cleveland`, `met`, `nasa`, `flickr`, and `mastodon`.
- Subjects come from the built-in per-source pools in `src/services/subjects.rs` (Openverse/Flickr: the full category list, Wikimedia: featured-picture subjects, the museums: catalogue subjects, NASA: space, Mastodon: open-license hashtags), rotated by least-used subject.
- `GALLERY_SYNC_QUERIES` replaces every pool with one comma-separated list; `GALLERY_SYNC_QUERY` replaces the rotation with one fixed subject.
- `GALLERY_FLICKR_KEY` is a free Flickr API key. Without it, the scheduled sync skips Flickr.
- Images below `GALLERY_MIN_LONGEST_SIDE` are skipped, and duplicates are skipped by remote ID, checksum, and visual fingerprint. Member uploads use `GALLERY_MIN_UPLOAD_LONGEST_SIDE` (default `1200`).

Run it manually once:

```sh
docker compose --env-file .env.production run --rm app gallery:sync
```

Only run one scheduler container. `on_one_runner()` protects against duplicate scheduled dispatches when using a shared cache store, which this setup does (`CACHE_STORE=database`).

## 7. Updates

```sh
git pull
docker compose --env-file .env.production up -d --build
```

The `migrate` service runs before the new app containers become healthy. Queue workers are replaced with the new image as well, so in-flight work is retried. If the release adds new image variants, run the one-time backfill after migrations:

```sh
docker compose --env-file .env.production run --rm app gallery:images:optimize
```

## 8. CI/CD

The repository has one workflow with two parts:

- `rust` and `frontend` jobs — fmt, clippy, Rust tests, typecheck, lint, and asset build.
- `publish` job — on a successful push to `main`, builds a production image, publishes it to `ghcr.io/arifkhan1990/naba-gallery`, and attaches the image archive to the `image-latest` release.

The server does not build images. A small autodeploy loop on the server compares the commit marker attached to the `image-latest` release with the one it last deployed, downloads the matching image archive only when they differ, tags it as the GHCR image locally, resets the compose checkout to `main`, runs migrations through the `migrate` service, and waits for `/up`. This avoids relying on a slow container-registry pull from the server.

### Server autodeploy

The script `deploy/server-autodeploy.sh` is safe to run repeatedly. Install it as a cron job:

```cron
*/5 * * * * flock -n /home/naba/server/state/naba-gallery-deploy.lock /home/naba/server/projects/naba-gallery/deploy/server-autodeploy.sh >> /home/naba/server/logs/naba-gallery-deploy.log 2>&1
```

First-time setup on the server:

```sh
mkdir -p /home/naba/server/state /home/naba/server/logs
git clone https://github.com/arifkhan1990/naba-gallery.git /home/naba/server/projects/naba-gallery
chmod +x /home/naba/server/projects/naba-gallery/deploy/server-autodeploy.sh
```

The production environment file is `/home/naba/naba-gallery.env` (set `ENV_FILE` to change it). It stays on the server and is never committed. It must include:

```ini
GALLERY_IMAGE=ghcr.io/arifkhan1990/naba-gallery:latest
```

The GHCR package is public, so the server can pull it without a registry token. A push to `main` updates `:latest`, republishes the `image-latest` release archive, and writes the commit marker (`naba-gallery-image.sha`) after the archive upload finishes; the cron job rolls it out within five minutes. Run the autodeploy script manually for an immediate deploy:

```sh
/home/naba/server/projects/naba-gallery/deploy/server-autodeploy.sh
```

### Deploying a specific commit

The workflow publishes `ghcr.io/arifkhan1990/naba-gallery:<commit-sha>` and attaches the image archive to the `image-latest` release for the server. The autodeploy loop always uses the archive; the GHCR tag is kept for other consumers.

## Useful commands

```sh
# Import 40 photographs manually
docker compose --env-file .env.production run --rm app gallery:import --count 40

# Generate missing responsive WebP variants (idempotent)
docker compose --env-file .env.production run --rm app gallery:images:optimize

# List scheduled tasks
docker compose --env-file .env.production run --rm app schedule:list

# Open a shell in the app image
docker compose --env-file .env.production run --rm app sh

# Stop everything
docker compose --env-file .env.production down
```

## Production checklist

- [ ] `APP_DEBUG=false`, strong `APP_KEY`
- [ ] Strong database and admin passwords
- [ ] `APP_URL=https://naba-gallery.nabasolution.tech` and `APP_DOMAIN=naba-gallery.nabasolution.tech`
- [ ] HTTPS enabled and `SESSION_SECURE_COOKIE=true`
- [ ] `MONEY_REQUIRE_KYC=true` before real seller payouts
- [ ] `MERCH_WEBHOOK_SECRET` set and partner webhooks configured
- [ ] `GALLERY_DISK=s3` and a CDN for image traffic
- [ ] Nightly Postgres backups
- [ ] At least one `queue` worker and one `scheduler`
- [ ] Keep the `gallery_storage` and `originals_storage` volumes if using local disks
- [ ] Back up the private `originals_storage` volume (member originals and print files)
- [ ] Verify `/merch`, `/merchandise-policy`, `/sitemap.xml`, and `/up` on the production host
