# Naba Gallery

A full-stack image gallery built with **Laravel for Rust**, **Inertia v3**, **React 19**, **TypeScript**, and **Tailwind CSS 4**.

Naba Gallery imports photographs from open online sources and also lets members upload their own work. It presents everything in a fast masonry gallery, then adds passwordless member studios, shared exhibition rooms, and timed ownership auctions with an escrow-backed wallet.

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

### Members, exhibitions & auctions

- Passwordless sign-in with a six-digit code sent by email or SMS
- Studio with uploads, owned-photo inventory, collections, and wallet
- Exhibition rooms with co-exhibitors invited by email or phone
- Add owned photographs from uploads, purchases, or collections
- Timed ownership auctions with escrow holds, minimum increments, reserves, buyouts, and anti-sniping extensions
- 10% platform fee per settled sale; the rest is credited to the seller's wallet
- Authorship never changes; ownership, exhibition, resale, and licensing rights transfer
- Per-image provenance timeline (upload, exhibitions, listings, sales)
- Withdrawal requests reviewed in the admin payout queue
- Wallet top-ups through bKash, SSLCommerz, or Stripe — provider sandbox, local sandbox, or live keys
- Queued email/SMS notifications when a bidder is outbid, wins, or sells a work
- Print-on-demand merchandise studio with live mockups, artist-set royalties, wallet checkout, and local print-partner fulfilment

### Admin studio

- Session login with admin-only guard and login throttling
- Dashboard with archive, auction, platform-fee, and payout statistics
- Photo browser with search, source filter, edit, feature, and delete
- Import panel with live progress (polling), counts, errors, and history
- CLI import command for seeding or batch work
- Configurable local/S3 gallery disk with optional CDN URLs
- Continuous scheduled auto-import (`gallery:sync`)
- Docker + Caddy deployment recipe

### Legal and policies

The public legal pack lives at `/legal`, with individual pages for the terms, privacy policy, acceptable use, copyright, auctions, wallet, exhibitions, and cookies. The source Markdown is in `docs/legal/`, and the internal checklist in `docs/legal/README.md` lists the placeholders, regulatory risks, and implementation gaps to close before launch.

Sign-in requires acceptance of the Terms, Privacy Policy, and Acceptable Use Policy. Acceptance is recorded in the `terms_acceptances` table with the terms version and IP address. Bump `TERMS_VERSION` in `src/http/handlers/auth.rs` when you publish a material change.

> The documents are a working template, not legal advice. Have Bangladeshi counsel review the money-flow, wallet, auction, tax, and data-protection sections before enabling real payments.

## Stack

| Layer | Technology |
| --- | --- |
| Backend | `laravel-rust` 0.1 |
| Database | PostgreSQL 17 |
| Queue | Database queue (`jobs` table) |
| Marketplace | Escrow wallet ledger, 10% platform fee, timed auctions |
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

## Member sign-in

Open <http://localhost:8000/login> and enter an email address or phone number. Naba Gallery sends a six-digit code; verifying it creates the account on first use, with no password or signup form.

- Email codes use the configured mailer. Locally `MAIL_MAILER=log`, so the code appears in the server log.
- SMS codes use `SMS_SENDER=log` locally and Telnyx in production. Set `LOG_LEVEL=info,laravel::sms=debug` to see SMS bodies locally.
- Codes expire after ten minutes, allow five attempts, and are rate limited per destination and IP.

## Exhibitions

1. Sign in and open **Studio → Upload photograph**.
2. Open **Exhibitions → New exhibition**, give the room a title, visibility, and optional dates.
3. Add owned photographs, then publish the room.
4. Invite co-exhibitors by email or phone. They sign in with a code, accept the invitation, and add photographs they own.
5. Public rooms appear at `/exhibitions`; private and draft rooms are visible only to members.

A room can mix uploads, purchased works, and photos pulled from a member's collections.

## Auctions and ownership

- A seller can list any photograph they currently own. The photo must already be in an exhibition when an exhibition is selected.
- Bids are placed in whole BDT. Each bid holds its full amount in the bidder's wallet until it is outbid or the auction settles.
- The minimum next bid is the current bid plus the seller's increment. Reserves are supported; a sale below the reserve ends without a transfer.
- A buyout price settles immediately at the buyout amount.
- A bid in the last two minutes extends the auction by two minutes to prevent sniping.
- Settlement runs every minute (`SettleAuctions`) or manually with `cargo run -- auctions:settle`.
- On settlement the winner's held funds are captured, a 10% platform fee is recorded, and the seller receives the net amount. Ownership moves to the winner; `photos.author` is never changed.
- The new owner can exhibit, download the original, resell, or remove the work from exhibition rooms. The provenance timeline on the photo page records every step.

### Wallets, fees, and payouts

All amounts are integer minor units (`poisha` for BDT); no floating-point money is stored. A wallet has `balance_cents` and `held_cents`; available funds are the difference. The platform fee is snapshotted on each auction so later fee-config changes do not alter live sales.

Sellers request withdrawals from **Studio → Wallet**. An admin reviews them at **Admin → Payouts**. Rejecting a request refunds the amount; marking it paid closes the request.

For local testing, `.env` sets `MONEY_DEMO_TOPUPS=true`, which shows an **Add demo funds** button in the wallet. Keep it `false` in production; use the payment gateways below for real top-ups.

### Payment gateways

Wallet top-ups support bKash, SSLCommerz, and Stripe. Each provider has two modes:

- **Provider sandbox** — add sandbox credentials and the app uses the provider's own test checkout.
- **Local sandbox** — leave the credentials empty and `PAYMENTS_SANDBOX=true`; the app shows `/payments/sandbox/...` with Approve, Fail, and Cancel buttons. No keys or real money are needed.

```ini
PAYMENTS_SANDBOX=true
PAYMENTS_PROVIDERS=bkash,sslcommerz,stripe

BKASH_MODE=sandbox
BKASH_APP_KEY=
BKASH_APP_SECRET=
BKASH_USERNAME=
BKASH_PASSWORD=

SSLCOMMERZ_MODE=sandbox
SSLCOMMERZ_STORE_ID=
SSLCOMMERZ_STORE_PASSWORD=

STRIPE_MODE=test
STRIPE_SECRET_KEY=
STRIPE_WEBHOOK_SECRET=
STRIPE_CURRENCY=USD
```

Add the matching sandbox keys and the same code starts using the provider sandbox. For production, set `PAYMENTS_SANDBOX=false`, switch the modes to live, and add the live keys. Provider sandboxes need to reach your callback URLs, so when testing with real sandbox keys locally set `APP_URL` to a public tunnel (for example ngrok) rather than `localhost`.

Provider callbacks:

| Provider | URL |
| --- | --- |
| bKash | `/payments/bkash/callback` |
| SSLCommerz success / fail / cancel / IPN | `/payments/sslcommerz/{success,fail,cancel,ipn}` |
| Stripe return / webhook | `/payments/stripe/return`, `/payments/stripe/webhook` |

A top-up is credited only after the provider confirms it: bKash executes and checks the amount, SSLCommerz validates with its validator API, and Stripe verifies the checkout session or the signed webhook. Payment intents and wallet credits are idempotent, so retries and duplicate callbacks cannot credit twice. Stripe charges in the configured `STRIPE_CURRENCY` (default USD) using the display conversion rate, while the wallet is credited in the base ledger currency.

### Merchandise studio

The merch module turns any licensed photograph into a physical product without leaving the platform:

- **Catalogue** at `/merch` with six starter products (tee, hoodie, mug, framed print, tote, notebook), per-market pricing in BDT or USD, and colour/size variants.
- **Real mockups** can be uploaded per product at **Admin → Merch products**. The built-in SVG silhouettes are the fallback, and the print area plus print resolution can be calibrated per product.
- **Live designer** at `/merch/{product}?photo={slug}`. Drag, zoom, and rotate the photograph inside the product's print area; the composition is stored as a `DesignTransform` and re-rendered server-side.
- **Licensing** at `/studio/merch`. Owners enable or disable merchandise per photograph, set a 0–60% royalty, and add an internal note. The licence follows ownership when a work is sold.
- **Checkout** supports the Naba wallet and cash on delivery in Bangladesh. International prices are converted to the BDT ledger at `MONEY_USD_RATE`; the order stores both the sale currency and the exact wallet charge.
- **COD** orders are produced before cash is collected; royalties stay pending until the partner marks the cash collected on delivery.
- **Print files** are composed at the product's configured print resolution (300 DPI by default) as transparent PNGs on the private `MERCH_PRINT_DISK`. The print partner downloads the file from its queue.
- **Royalties** are recorded when payment succeeds, held as pending during production, and credited to the rights holder's wallet once the partner marks the parcel shipped. Cancelling before production reverses the pending royalty and refunds the wallet.
- **Fulfilment** assigns a local `merch_vendors` partner automatically for Bangladesh orders. International orders are submitted to Gelato or Printful when an API key is configured; otherwise they stay in a manual release queue.
- **Partner API** submits a signed print-file URL, product/variant SKU, shipping address, and quantity. Gelato and Printful webhooks can move the order through production, shipping, and delivery and release royalties automatically.
- **Returns** allow a refund or replacement request within 14 days of delivery. Refunds reverse the credited royalty; replacements create a zero-charge child order and a fresh fulfilment job.
- **Invoices** are available to the buyer and admin at `/merch/orders/{reference}/invoice`, with a print/save-as-PDF layout.
- **KYC/AML** adds an identity profile and admin review. Set `MONEY_REQUIRE_KYC=true` before enabling real payouts; large withdrawals are flagged at `MONEY_AML_REVIEW_CENTS`.
- **Admin** at `/admin/merch` manages product pricing per market, order transitions, royalty ledger, and print-partner portal access.

Seed the starter catalogue and the Dhaka print partner once:

```sh
cargo run -- merch:seed
```

Add additional products at **Admin → Merch products → New product**: name, category, mockup, print area, Bangladesh/International pricing, and one or more colour/size variants. The mockup photo and partner SKUs can be set on the edit screen right after creation. The seeder is idempotent and only adds the starter catalogue.

Then attach the print partner to a member account at **Admin → Print partners**; that member sees **Print queue** in the site header. Configure the module with:

```ini
MERCH_ENABLED=true
MERCH_DEFAULT_ROYALTY_PERCENT=15
MERCH_MAX_QUANTITY=10
MERCH_PRINT_DPI=300
MERCH_PRINT_DISK=gallery-originals
MERCH_GELATO_API_KEY=
MERCH_GELATO_BASE_URL=https://order.gelatoapis.com/v4
MERCH_PRINTFUL_API_KEY=
MERCH_PRINTFUL_BASE_URL=https://api.printful.com
MERCH_WEBHOOK_SECRET=
MONEY_REQUIRE_KYC=true
MONEY_AML_REVIEW_CENTS=10000000
```

Set each variant's partner SKU at **Admin → Merch products → Variants** (Gelato product UID or Printful numeric variant id). Point the partner webhook at `https://naba-gallery.nabasolution.tech/webhooks/merch/gelato?token=$MERCH_WEBHOOK_SECRET` (or send the secret in `X-Merch-Webhook-Secret`). If a variant has no partner SKU, the submission fails visibly in the admin order and can be retried after the SKU is filled in.

The licensing terms are published at `/merchandise-policy`. For a production launch, connect a real Gelato or Printful account (or a local partner with a signed SLA) and have counsel review the merchandise, consumer-return, and tax sections.

### Auction notifications

Outbid bidders and auction winners, plus sellers of settled works, receive email and SMS notifications. They are queued through the normal queue worker, so a slow mail or SMS provider never blocks a bid or settlement. Configure `MAIL_MAILER` and `SMS_SENDER` as described above; in local development both channels write to the log.

### Protected originals

Imported open-license photos remain downloadable. For member-uploaded and purchased photos, `/photos/{slug}/download` and `/media/.../original.*` require the current owner (or an admin); the public web sizes remain visible.

Member-upload originals are written to a separate private disk, `GALLERY_ORIGINALS_DISK` (default `gallery-originals`, backed by `storage/app/originals`). The `/media` route streams them through the app and never redirects an owner-only original to the CDN. For S3, add a private bucket and set:

```ini
GALLERY_ORIGINALS_DISK=gallery-originals-s3
GALLERY_ORIGINALS_S3_BUCKET=naba-gallery-originals
GALLERY_ORIGINALS_S3_REGION=eu-central-1
GALLERY_ORIGINALS_S3_KEY=...
GALLERY_ORIGINALS_S3_SECRET=...
GALLERY_ORIGINALS_S3_PATH_STYLE=false
```

Keep the bucket private. The public CDN/bucket should contain only the generated web sizes and imported open-license originals. Local `.env` files and `storage/app/originals` are git-ignored; never commit provider secrets or member originals. To move existing owned originals from the old gallery disk to the private originals disk:

```sh
cargo run -- gallery:originals:sync
```

### Responsive images

Each photograph is stored with JPEG fallbacks (`thumb.jpg`, `medium.jpg`, `large.jpg`) and responsive WebP variants at 360/480/720/720/1400/1600/2400 pixels. Pages use `srcset`/`sizes` so phones download roughly 10–30 KB thumbnails instead of 100 KB JPEGs. Public variants are served from `/images/...` without a session cookie and with `Cache-Control: public, max-age=31536000, immutable`; `/media/...` remains the protected route for originals.

New imports and uploads generate every variant automatically. After upgrading an existing archive, generate the WebP files once:

```sh
# Local binary
cargo run -- gallery:images:optimize

# Or inside the deployed container
docker compose --env-file .env.production run --rm app gallery:images:optimize
```

The command is idempotent, skips photographs whose variants already exist, and accepts `--limit=100` for a trial run or `--force` to rebuild. Run it before pointing the frontend at the new release so no WebP request 404s.

### Duplicate cleanup

Every import and upload is fingerprinted with a perceptual hash, a difference hash, and a 32×32 grayscale signature. A photograph is skipped when the archive already holds the same picture, even if it arrives from a different source, at another size, or re-encoded as JPEG/WebP.

Existing archives need their fingerprints once. The dedupe command fills missing fingerprints and removes duplicate rows, keeping the best copy (member uploads and photographs with ownership, auction, exhibition, favorite, or collection activity are preferred). Preview first:

```sh
cargo run -- gallery:images:dedupe --dry-run
cargo run -- gallery:images:dedupe
```

In a deployed container:

```sh
docker compose --env-file .env.production run --rm app gallery:images:dedupe --dry-run
docker compose --env-file .env.production run --rm app gallery:images:dedupe
```

The command is repeatable; `--refresh` recomputes every fingerprint.

## Importing photographs

Most sources are keyless. Flickr needs a free API key; Mastodon needs no key.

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

# CC-licensed Flickr photography (needs GALLERY_FLICKR_KEY)
cargo run -- gallery:import --source flickr --query landscape --count 20

# Openly licensed Mastodon photos (no key)
cargo run -- gallery:import --source mastodon --query ccbysa --count 20
```

`--query` is optional; searchable sources fall back to a sensible default subject.
Images smaller than `GALLERY_MIN_LONGEST_SIDE` (1600px by default) are skipped so the
archive stays high-resolution. Member uploads use a separate, lower floor:
`GALLERY_MIN_UPLOAD_LONGEST_SIDE` (1200px by default).

Or use **Admin → Imports**. The import is queued, so keep `npm run dev:queue` (or `cargo run -- queue:work`) running. The import page polls for live progress.

Limits: 1–200 photographs per run. Duplicates are skipped by remote ID, SHA-256 checksum, and visual fingerprint.

### What happens to an image

1. The selected source API is queried for the next page of high-resolution results.
2. The largest practical original is downloaded with a timeout, retries, a 30 MiB size cap, and an 80-megapixel decode guard.
3. The original is stored on the configured gallery disk at `photos/{checksum[..2]}/{checksum}/original.{ext}`.
4. Three JPEG variants are generated: `thumb.jpg` (720w), `medium.jpg` (1400w), and `large.jpg` (2400w).
5. A perceptual fingerprint, a 24px LQIP data URI, dominant color, color family, orientation, and dimensions are stored with the record.
6. Tags and source/license metadata are attached.
7. The first three photographs in a fresh archive are featured automatically.

Public pages never hotlink the remote image. They request `/media/...`, which serves the configured gallery disk (local or S3) and redirects to `GALLERY_CDN_URL` when one is set.

## Scheduled work

The scheduler imports new photographs every 30 minutes and settles due auctions every minute:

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

The run splits `GALLERY_AUTO_IMPORT_COUNT` across the configured sources, rotates the
least-used subject, and resumes each subject from the results earlier runs already
consumed, so a short run still moves forward instead of re-reading page one. It
continues when one source is unavailable and stops once the archive reaches
`GALLERY_MAX_PHOTOS`.

Out of the box each kind of source uses a subject pool from
`src/services/subjects.rs`:

- **Openverse** rotates the full editorial category list: technology, business,
  e-commerce, people, health, fashion, architecture, food, nature, travel, education,
  and the niche subjects around them.
- **Wikimedia Commons** rotates subjects that featured pictures actually cover:
  landscapes, architecture, transport, wildlife, food, and craft.
- **The Met and Cleveland** rotate catalogue subjects such as portraits, still life,
  flowers, fashion, and sculpture.
- **NASA** rotates space and Earth subjects.
- **Flickr** rotates the full editorial category list and requests only CC-licensed
  photos. Set `GALLERY_FLICKR_KEY` to enable it.
- **Mastodon** rotates openly licensed hashtags (`cc0`, `publicdomain`, `ccbysa`,
  `ccby`, and related). It needs no API key.

Each imported photograph is tagged with its search subject, so the category shows up in
the gallery's tag filters. Set `GALLERY_SYNC_QUERIES` to a comma-separated list to
replace every pool, or `GALLERY_SYNC_QUERY` to pin one subject for every searchable
source.

Picsum lists about 1000 photographs in total, and anonymous Openverse requests stop
after 240 results per subject, which is why the importer rotates subjects instead of
draining a single search.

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
| `GALLERY_SYNC_QUERIES` | Comma-separated list that replaces the built-in per-source subjects |
| `GALLERY_SYNC_QUERY` | Optional single subject that replaces the rotation |
| `GALLERY_FLICKR_KEY` | Free Flickr API key; without it the Flickr source is disabled |
| `GALLERY_MASTODON_INSTANCE` | Mastodon instance for public hashtag timelines (default `mastodon.social`) |
| `GALLERY_MIN_LONGEST_SIDE` | Reject imports below this longest side (default `1600`) |
| `GALLERY_MIN_UPLOAD_LONGEST_SIDE` | Reject member uploads below this longest side (default `1200`) |
| `MONEY_CURRENCY` | Ledger currency, default `BDT` |
| `MONEY_USD_RATE` | Display-only BDT-per-USD rate (default `120`) |
| `MONEY_PLATFORM_FEE_PERCENT` | Platform fee on new auctions (default `10`) |
| `MONEY_MIN_WITHDRAWAL_CENTS` | Minimum withdrawal in minor units (default `50000` = ৳500) |
| `MONEY_DEMO_TOPUPS` | Show a local-only demo top-up button |
| `PAYMENTS_*`, `BKASH_*`, `SSLCOMMERZ_*`, `STRIPE_*` | Payment gateways, modes, and credentials |
| `GALLERY_ORIGINALS_DISK` | Private disk for member originals (default `gallery-originals`) |
| `GALLERY_ORIGINALS_S3_*` | Optional private S3 bucket for originals |
| `SMS_SENDER` / `SMS_FROM` / `TELNYX_KEY` | SMS delivery for sign-in codes and invitations |
| `MAIL_MAILER` / `RESEND_API_KEY` | Email delivery for sign-in codes and invitations |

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
# APP_URL=https://naba-gallery.nabasolution.tech
# APP_DOMAIN=naba-gallery.nabasolution.tech
docker compose --env-file .env.production up -d --build
```

The production app joins the shared `srv-edge` proxy network as `srv-naba-gallery` and is served at **https://naba-gallery.nabasolution.tech**. On a host that does not have that network yet, create it once with `docker network create srv-edge` before starting the stack.

On the shared Naba server, the central Caddy instance routes the public host to the app. Install `deploy/srv-site.caddy` as `/home/naba/server/core/caddy/sites/naba-gallery.caddy` and reload Caddy. The public URL is **https://naba-gallery.nabasolution.tech**; the shared Cloudflare Tunnel and wildcard DNS handle TLS.

## Testing

```sh
cargo test
npm run types:check
npm run check
npm run build
```

The debug test build is stack-heavy. If an auction test overflows the default 2 MB test-thread stack, run `RUST_MIN_STACK=4194304 cargo test`.

The suite covers the public gallery, search/filtering, photo pages, downloads, favorites, collections, admin authentication/editing, the import pipeline, passwordless email/phone sign-in, uploads and owner-only originals, exhibition invitations and contributions, auction bids/escrow/settlement/fee splits, local sandbox payment top-ups with idempotent crediting, auction notifications, and admin payout handling.

## Sources and licensing

- **Picsum** — demo photographs originally published on Unsplash, shown under the [Unsplash License](https://unsplash.com/license).
- **Openverse** — openly licensed media; each photo stores its Creative Commons license and source URL.
- **Wikimedia Commons** — featured photographs; most are CC BY-SA, CC BY, or public domain.
- **Cleveland Museum of Art** — CC0 open-access images, including paintings and photographs.
- **The Met** — public-domain (CC0) artworks from the Open Access collection.
- **NASA** — space and Earth imagery under the [NASA media guidelines](https://www.nasa.gov/nasa-brand-center/images-and-media/).
- **Flickr** — CC-licensed photos from the Flickr community via the official API; the license and creator are stored with each photo.
- **Mastodon** — photos posted with open-license hashtags (`#cc0`, `#publicdomain`, `#ccbysa`, `#ccby`) on public Mastodon timelines.

Instagram, Facebook, Pinterest, and X do not offer public image-search/import APIs for
third-party galleries. Scraping them violates their terms of service, so they are not
supported. Importing your own connected account's media through their official APIs
would be a separate feature.

Photographs and artworks remain the property of their creators. The gallery displays credit and a license link on every photo page. Check the source license before using an image commercially.

## Project layout

- `src/http/handlers/` — gallery, auth, studio, exhibitions, auctions, admin
- `src/models/` — photos, users, collections, exhibitions, auctions, bids, ownership, wallets
- `src/actions/auctions.rs` — bid locking, anti-sniping, settlement, fee splits
- `src/actions/wallets.rs` — escrow holds, releases, captures, credits, payouts
- `src/actions/ownership.rs` — ownership transfers and provenance events
- `src/services/otp.rs` — passwordless code delivery and verification
- `src/services/payments/` — bKash, SSLCommerz, and Stripe checkout + callbacks
- `src/notifications.rs` — outbid, winner, and seller email/SMS notifications
- `src/jobs/settle_auctions.rs` — scheduled auction settlement
- `src/jobs/import_photos.rs` — background import runner
- `src/services/gallery.rs` — source fetchers for Picsum, Openverse, Wikimedia, Cleveland, The Met, NASA, Flickr, and Mastodon
- `src/services/images.rs` — checksum, visual fingerprint, resize, LQIP, dominant color
- `src/actions/photos.rs` — download/store/import/tag/deduplicate operations
- `src/console/gallery_dedupe.rs` — fingerprint backfill and duplicate cleanup
- `resources/js/pages/` — Inertia pages
- `resources/js/components/gallery/` — masonry, lightbox, filters, pickers
- `database/migrations/` — gallery and admin schema
