# OLYSSIPO Publishing

The OLYSSIPO Publishing platform: author portal, ISBN allocation,
catalogue registry, royalty splits and metadata export.

Authors see OLYSSIPO — our ISBN block, production and dashboard.
Distribution runs through direct retailer accounts (Amazon, Apple
Books, Kobo, Google Play Books, Barnes & Noble) and aggregator/print
pipes (Draft2Digital, IngramSpark) behind the scenes.

**Author portal:** https://simoesctt.github.io/olyssipo-publishing/

## Status

Phase 1 (GitHub only) — see [ARCHITECTURE.md](ARCHITECTURE.md) for
what runs now, its limits, and the Phase 2 server plan.

Current status notes:

- **ISBN block:** `config/publisher.conf` holds a placeholder prefix.
  Real ISBNs start only after NLB publisher registration allocates the
  OLYSSIPO block. Numbers from the placeholder are not real ISBNs.
- **Pricing:** set on 2026-12-21 after a market check — Ebook
  US$299, Ebook + Print US$499, Full Service US$999; regional Malay
  and Portuguese educational/community titles US$149 / US$249.
  First five accepted authors: 50% off the package fee for
  testimonial rights. See [PRICING.md](PRICING.md).
- **Royalty split default:** retailer 30% of list, distribution pipe
  10% (0% on direct channels), remainder split 70% author /
  30% OLYSSIPO. Configurable per title.
- **Payments:** manual invoicing until the Phase 2 server.

## Core tool

Std-only Rust, no dependencies.

```sh
cargo test
cargo run -- validate 978-0-306-40615-7
cargo run -- allocate --title "My Book" --author "A. Author" \
  --format ebook --language en --price-cents 999 --currency USD
cargo run -- royalty --list-cents 999
cargo run -- catalogue
cargo run -- export          # ONIX-like JSON
```

The catalogue registry is `data/catalogue.jsonl` (one JSON record per
edition). ISBN title numbers are allocated in order and never reused.

## Submissions

The portal form generates a structured submission JSON or opens a
GitHub issue. Manuscripts are never uploaded to this public repo.

## Licence

Source-Available Licence 1.0 — see [LICENSE](LICENSE). Authors retain
copyright in their works; the licence covers the platform software.
