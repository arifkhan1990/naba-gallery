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

- `APP_URL` and `APP_DOMAIN`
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

The `migrate` service runs first, then `app`, `queue`, and `scheduler` start. The app is available at `http://SERVER:8000`.

Check the logs:

```sh
docker compose --env-file .env.production logs -f app
docker compose --env-file .env.production ps
```

## 3. HTTPS with Caddy

Set `APP_DOMAIN` to a domain whose A/AAAA records point at the server, then start the optional Caddy service:

```sh
docker compose --env-file .env.production --profile https up -d
```

Caddy requests and renews certificates automatically and proxies to `app:8000`. Ports 80 and 443 must be reachable.

## 4. Object storage and CDN

Set these in `.env.production`:

```ini
GALLERY_DISK=s3
GALLERY_CDN_URL=https://images.example.com
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-central-1
AWS_BUCKET=naba-gallery
```

`GALLERY_CDN_URL` is optional. When it is set, `/media/...` requests redirect to it. Without a CDN, the app streams files from S3 itself, so a public bucket or CDN is recommended for production traffic.

Copy images that already exist on the local public disk to the new gallery disk:

```sh
docker compose --env-file .env.production run --rm app gallery:storage:sync
```

New imports write directly to the configured disk. The `gallery_storage` volume is only used when `GALLERY_DISK=public`.

## 5. Scheduled imports

The scheduler runs `SyncGallery` every 30 minutes:

```ini
GALLERY_AUTO_IMPORT=true
GALLERY_AUTO_IMPORT_COUNT=40
GALLERY_MAX_PHOTOS=2500
GALLERY_SYNC_SOURCES=picsum,openverse,wikimedia,cleveland,met,nasa
GALLERY_SYNC_QUERIES=
GALLERY_SYNC_QUERY=
GALLERY_MIN_LONGEST_SIDE=1600
```

- `GALLERY_AUTO_IMPORT_COUNT` is split across the configured sources.
- `GALLERY_MAX_PHOTOS` stops the importer once the archive is that large.
- `GALLERY_SYNC_SOURCES` accepts `picsum`, `openverse`, `wikimedia`, `cleveland`, `met`, and `nasa`.
- Subjects come from the built-in per-source pools in `src/services/subjects.rs` (Openverse: the full category list, Wikimedia: featured-picture subjects, the museums: catalogue subjects, NASA: space), rotated by least-used subject.
- `GALLERY_SYNC_QUERIES` replaces every pool with one comma-separated list; `GALLERY_SYNC_QUERY` replaces the rotation with one fixed subject.
- Images below `GALLERY_MIN_LONGEST_SIDE` are skipped, and duplicates are skipped by remote ID and checksum.

Run it manually once:

```sh
docker compose --env-file .env.production run --rm app gallery:sync
```

Only run one scheduler container. `on_one_runner()` protects against duplicate scheduled dispatches when using a shared cache store, which this setup does (`CACHE_STORE=database`).

## 6. Updates

```sh
git pull
docker compose --env-file .env.production up -d --build
```

The `migrate` service runs before the new app containers become healthy. Queue workers are replaced with the new image as well, so in-flight work is retried.

## 7. CI/CD

The repository has two workflows:

- `.github/workflows/ci.yml` — fmt, clippy, Rust tests, typecheck, lint, and asset build.
- `.github/workflows/deploy.yml` — after CI passes on `main`, builds a production image and deploys it on the self-hosted runner.

The deploy workflow builds and pushes `ghcr.io/arifkhan1990/naba-gallery` on a GitHub-hosted runner, then the server's self-hosted runner pulls the image and runs Docker Compose. This avoids building on the server's slower network.

### One-time runner setup

On the server, install a runner labeled `naba-gallery`:

```sh
cd ~
cp -a actions-runner actions-runner-naba-gallery
cd actions-runner-naba-gallery
rm -rf .runner .credentials _work
./config.sh \
  --url https://github.com/arifkhan1990/naba-gallery \
  --token "$RUNNER_TOKEN" \
  --labels naba-gallery \
  --unattended \
  --replace
nohup ./run.sh >> runner.log 2>&1 &
```

Add a user cron entry so it starts after a reboot:

```cron
@reboot cd /home/naba/actions-runner-naba-gallery && ./run.sh >> runner.log 2>&1
```

The runner must run as `naba` with access to the Docker socket.

### Repository variables

Set these under **Settings → Secrets and variables → Actions → Variables**:

| Variable | Value |
| --- | --- |
| `DEPLOY_ENABLED` | `true` (keeps automatic deploys off until the server is ready) |
| `PRODUCTION_ENV_FILE` | `/home/naba/naba-gallery.env` (optional override) |
| `COMPOSE_PROFILES` | `https` if Caddy is enabled, otherwise empty |

The production environment file stays on the server and is never committed. The deploy workflow uses `GITHUB_TOKEN` for GHCR access; no extra registry token is needed.

Push to `main` or run **Deploy → Run workflow** manually. The workflow waits for `/up` after deployment and fails with the app logs if the health check does not pass.

## Useful commands

```sh
# Import 40 photographs manually
docker compose --env-file .env.production run --rm app gallery:import --count 40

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
- [ ] HTTPS enabled
- [ ] `GALLERY_DISK=s3` and a CDN for image traffic
- [ ] Nightly Postgres backups
- [ ] At least one `queue` worker and one `scheduler`
- [ ] Keep the `gallery_storage` volume if `GALLERY_DISK=public`
