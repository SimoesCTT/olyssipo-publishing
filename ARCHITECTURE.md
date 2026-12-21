# OLYSSIPO Publishing — Architecture

## The idea

OLYSSIPO is the publishing house authors see: our ISBN block, our
production, our dashboard, our royalty split. Behind it, distribution
pipes we do not need to own on day one — direct retailer accounts
(Amazon KDP, Apple Books, Kobo Writing Life, Google Play Books,
Barnes & Noble Press) plus aggregator/print pipes (Draft2Digital,
IngramSpark) for the library and print tail. Authors never deal with
the pipes; they deal with OLYSSIPO.

## Phase 1 — GitHub only (now)

Everything runs on GitHub, free:

| Piece | How |
|---|---|
| Author portal | Static site in `docs/`, served by GitHub Pages |
| Submissions | Form generates a structured JSON record (download/email) or opens a GitHub issue from the template. **No manuscript upload** — a public repo is the wrong place for unpublished work |
| Catalogue registry | `data/catalogue.jsonl`, one JSON record per edition, versioned in git |
| ISBN allocation | `olyssipo allocate` CLI against the configured block in `config/publisher.conf` |
| Royalties | `olyssipo royalty` calculator; splits recorded per title |
| Metadata export | `olyssipo export` emits ONIX-like JSON for retailer/library feeds |
| CI | GitHub Actions runs the Rust test suite on every push |

Limits of Phase 1, stated plainly:

- **No private uploads.** Manuscripts move by private email/link only.
- **No author accounts or login.** The portal is a public brochure + form.
- **No payments.** Publishing fees are invoiced manually (e.g. Stripe
  payment links) until Phase 2.
- **No secrets in the repo.** Retailer credentials, API keys and tax
  documents never enter git.
- **ISBN block is a placeholder** until NLB publisher registration
  allocates the real block. Numbers allocated before then are not real
  ISBNs and must never be printed on a book.

## Phase 2 — A server (later)

Yes, a server is needed once authors, manuscripts and money move
through the platform rather than around it. What it adds:

1. **Author accounts** — signup, login, per-author dashboard.
2. **Private manuscript storage** — object storage with signed URLs,
   virus/format checks, version history.
3. **Payments** — Stripe checkout for publishing fees, royalty payouts
   to authors, tax forms (W-8BEN etc. for retailer withholding).
4. **Database** — catalogue, submissions, sales and royalty ledger
   (the Phase 1 JSONL registry imports directly).
5. **Conversion workers** — DOCX → EPUB/print PDF, cover checks,
   EPUBCheck validation, barcode generation from allocated ISBNs.
6. **Distribution feeds** — real ONIX 3.0 XML, retailer API uploads
   where available, scheduled price/metadata updates.
7. **Email** — submission acknowledgements, royalty statements.

### Migration path

The Phase 1 core is deliberately server-shaped: the Rust library
(ISBN, registry, royalties, export) becomes the server's domain layer
unchanged; the static portal becomes the server's front end; the JSONL
registry seeds the database. Nothing built now is thrown away.

### Hosting cost options (no spend until Phase 2 is approved)

- **Free tier first:** Render/Railway/Fly.io free or hobby tiers for
  the app, managed Postgres free tier, Cloudflare R2 / Backblaze B2
  for manuscript storage (pennies per GB). Suitable for launch volume.
- **Small VPS:** ~US$5–10/month (Hetzner etc.) running the Rust binary
  + Postgres + object storage. Cheapest predictable option at scale.
- **Domain + email:** ~US$15–25/year when a public domain is wanted.

Rule: no server, domain or subscription is bought until Americo
approves the specific spend.

## ISBN block

Singapore NLB is the ISBN agency; issuance to Singapore publishers is
free, with legal deposit (two print copies or one electronic copy per
title). After registration, replace `isbn_block_prefix` in
`config/publisher.conf` with the allocated block, set
`isbn_block_registered=true`, and only then allocate ISBNs for real
books. One ISBN per format and per language; title numbers are never
reused.
