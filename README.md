# Naba Gallery

A full-stack image gallery built with **Laravel for Rust**, **Inertia v3**, **React 19**, **TypeScript**, and **Tailwind CSS 4**.

Naba Gallery imports photographs from open online sources, downloads and stores the originals, generates web-ready variants, and presents them in a fast masonry gallery with search, filters, lightbox, favorites, and collections.

## Features

### Public gallery

- Masonry archive with infinite scroll (cursor pagination)
- Full-text search across title, description, and author
- Filters for source, orientation, color family, and tags
- Featured photographs in the hero collage
- Lightbox with keyboard navigation, download, copy link, favorite, and “collect”
- Photo detail pages with credit, license, dimensions, tags, and related photographs
- Server-rendered titles, descriptions, Open Graph tags, canonical URLs, and a generated sitemap
- Session-based favorites and collections (persist for 30 days)
- Public collection sharing by slug
- Auto light/dark theme with a manual toggle

### Admin studio

- Session login with admin-only guard and login throttling
- Dashboard with archive statistics and recent activity
- Photo browser with search, source filter, edit, feature, and delete
- Import panel with live progress (polling), counts, errors, and history
- CLI import command for seeding or batch work
- Configurable local/S3 gallery disk with optional CDN URLs
- Continuous scheduled auto-import (`gallery:sync`)
- Docker + Caddy deployment recipe

## Stack

| Layer | Technology |
| --- | --- |
| Backend | `laravel-rust` 0.1 |
| Database | PostgreSQL 17 |
| Queue | Database queue (`jobs` table) |
| Storage | Configurable gallery disk (public/S3), served through `/media` |
| Frontend | Inertia v3 + React 19 + TypeScript + Tailwind 4 |
| Images | `image` crate: JPEG/PNG/WebP/GIF decode, JPEG variants, LQIP placeholder |
| Icons | Lucide React |

## Quick start

Requirements: Rust 1.99+, Node 22.18+ (or 24.11+), PostgreSQL 17.

```sh
cp .env.example .env
# Set DATABASE_URL and generate an application key:
cargo run -- key:generate

cargo run -- migrate --seed
npm install
npm run dev
```

`npm run dev` starts the Rust server, a queue worker, and Vite together. Open <http://localhost:8000>.

If you prefer separate processes:

```sh
cargo run
cargo run -- queue:work
npm run dev:vite
```

### Admin login

The seeder creates an admin from the `ADMIN_EMAIL` and `ADMIN_PASSWORD` environment variables in `.env`:

```ini
ADMIN_EMAIL=admin@naba.gallery
ADMIN_PASSWORD=password
```

Sign in at <http://localhost:8000/admin/login> and change the password in production.

## Importing photographs

No API keys are required for the included demo sources.

```sh
# 40 photographs from Picsum
cargo run -- gallery:import --count 40

# Search Openverse for mountains
cargo run -- gallery:import --source openverse --query mountains --count 20

# Featured pictures from Wikimedia Commons
cargo run -- gallery:import --source wikimedia --count 20

# CC0 highlights from the Cleveland Museum of Art
cargo run -- gallery:import --source cleveland --count 20

# Public-domain artworks from The Met
cargo run -- gallery:import --source met --count 20

# NASA's image library
cargo run -- gallery:import --source nasa --count 20
```

`--query` is optional; searchable sources fall back to a sensible default subject.
Images smaller than `GALLERY_MIN_LONGEST_SIDE` (1600px by default) are skipped so the
archive stays high-resolution.

Or use **Admin → Imports**. The import is queued, so keep `npm run dev:queue` (or `cargo run -- queue:work`) running. The import page polls for live progress.

Limits: 1–200 photographs per run. Duplicates are skipped by remote ID and SHA-256 checksum.

### What happens to an image

1. The selected source API is queried for the next page of high-resolution results.
2. The largest practical original is downloaded with a timeout, retries, a 30 MiB size cap, and an 80-megapixel decode guard.
3. The original is stored on the configured gallery disk at `photos/{checksum[..2]}/{checksum}/original.{ext}`.
4. Three JPEG variants are generated: `thumb.jpg` (720w), `medium.jpg` (1400w), and `large.jpg` (2400w).
5. A 24px LQIP data URI, dominant color, color family, orientation, and dimensions are stored with the record.
6. Tags and source/license metadata are attached.
7. The first three photographs in a fresh archive are featured automatically.

Public pages never hotlink the remote image. They request `/media/...`, which serves the configured gallery disk (local or S3) and redirects to `GALLERY_CDN_URL` when one is set.

## Scheduled imports

The scheduler imports new photographs every 30 minutes:

```ini
GALLERY_AUTO_IMPORT=true
GALLERY_AUTO_IMPORT_COUNT=40
GALLERY_MAX_PHOTOS=2500
GALLERY_SYNC_SOURCES=picsum,openverse,wikimedia,cleveland,met,nasa
GALLERY_SYNC_QUERIES=landscape,mountain,forest,ocean,desert,city,architecture,portrait,street,wildlife,flowers,snow,waterfall,lake,sunset,valley,coast,autumn,night,river
GALLERY_SYNC_QUERY=
GALLERY_MIN_LONGEST_SIDE=1600
```

The run splits `GALLERY_AUTO_IMPORT_COUNT` across the configured sources, rotates the
least-used subject from `GALLERY_SYNC_QUERIES`, and resumes each subject from the
results earlier runs already consumed, so a short run still moves forward instead of
re-reading page one. It continues when one source is unavailable and stops once the
archive reaches `GALLERY_MAX_PHOTOS`.

Picsum lists about 1000 photographs in total, and anonymous Openverse requests stop
after 240 results per subject, which is why the importer rotates subjects instead of
draining a single search. Set `GALLERY_SYNC_QUERY` to pin one subject for every
searchable source.

Run it manually with:

```sh
cargo run -- gallery:sync
```

Add the usual scheduler cron entry in production:

```cron
* * * * * cd /path/to/naba-gallery && ./naba-gallery schedule:run >> /dev/null 2>&1
```

Docker runs `schedule:work` in the `scheduler` service instead. For continuous local
collection, keep `cargo run -- schedule:work` running next to the web and queue workers.

## Configuration

Key environment variables:

| Variable | Purpose |
| --- | --- |
| `DATABASE_URL` | PostgreSQL connection |
| `APP_URL` | Application URL |
| `SESSION_LIFETIME` | Favorites/collections session lifetime (default `43200` minutes) |
| `ADMIN_EMAIL` / `ADMIN_PASSWORD` | Seeded admin account |
| `QUEUE_CONNECTION` | `database` for production/dev workers, `sync` in tests |
| `FILESYSTEM_DISK` | Default disk for other application files |
| `GALLERY_DISK` | Gallery disk: `public` (local) or `s3` |
| `GALLERY_CDN_URL` | Optional CDN base URL used by `/media/...` |
| `GALLERY_AUTO_IMPORT` / `GALLERY_AUTO_IMPORT_COUNT` | Enable the scheduled sync and set the total images per run |
| `GALLERY_MAX_PHOTOS` | Stop the automatic import at this photograph count (default `2500`) |
| `GALLERY_SYNC_SOURCES` | Comma-separated source list for the scheduled sync |
| `GALLERY_SYNC_QUERIES` | Search subjects rotated across scheduled runs |
| `GALLERY_SYNC_QUERY` | Optional single subject that replaces the rotation |
| `GALLERY_MIN_LONGEST_SIDE` | Reject imports below this longest side (default `1600`) |

### S3 / CDN

Enable the S3 Cargo feature (already enabled) and set:

```ini
GALLERY_DISK=s3
GALLERY_CDN_URL=https://images.example.com
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-central-1
AWS_BUCKET=naba-gallery
```

Copy existing local images to the new disk:

```sh
cargo run -- gallery:storage:sync
```

## Deployment

A production Docker setup is included. See [deploy/README.md](deploy/README.md) for environment setup, HTTPS with Caddy, S3/CDN, migrations, queue workers, and the scheduler.

```sh
cp .env.production.example .env.production
docker compose --env-file .env.production up -d --build
```

## Testing

```sh
cargo test
npm run types:check
npm run check
npm run build
```

The suite covers the public gallery, search/filtering, photo pages, downloads, favorites, collections, admin authentication/editing, and the import pipeline with faked HTTP responses and a fake storage disk.

## Sources and licensing

- **Picsum** — demo photographs originally published on Unsplash, shown under the [Unsplash License](https://unsplash.com/license).
- **Openverse** — openly licensed media; each photo stores its Creative Commons license and source URL.
- **Wikimedia Commons** — featured photographs; most are CC BY-SA, CC BY, or public domain.
- **Cleveland Museum of Art** — CC0 open-access images, including paintings and photographs.
- **The Met** — public-domain (CC0) artworks from the Open Access collection.
- **NASA** — space and Earth imagery under the [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/).

Photographs and artworks remain the property of their creators. The gallery displays credit and a license link on every photo page. Check the source license before using an image commercially.

## Project layout

- `src/http/handlers/` — public gallery, favorites, collections, admin studio
- `src/models/` — `Photo`, `Tag`, `Favorite`, `Collection`, `ImportRun`, `User`
- `src/jobs/import_photos.rs` — background import runner
- `src/services/gallery.rs` — source fetchers for Picsum, Openverse, Wikimedia, Cleveland, The Met, and NASA
- `src/services/images.rs` — checksum, resize, LQIP, dominant color
- `src/actions/photos.rs` — download/store/import/tag operations
- `resources/js/pages/` — Inertia pages
- `resources/js/components/gallery/` — masonry, lightbox, filters, pickers
- `database/migrations/` — gallery and admin schema
