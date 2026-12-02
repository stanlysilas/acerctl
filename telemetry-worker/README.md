# AcerCtl installation counter

This Worker stores one SHA-256 installation ID per registered app installation in D1. It does not store hardware identifiers, settings, request timestamps, or activity history.

## Deploy or update

From this directory, apply the schema and deploy with Wrangler:

```sh
npx wrangler d1 execute acerctl-telemetry --remote --file=./schema.sql
npx wrangler deploy
```

The public endpoints are `GET /v1/count`, `GET /v1/downloads`, and `POST /v1/register` with JSON body `{"id_hash":"<64 lowercase hexadecimal characters>"}`. The database primary key makes registration idempotent. Download totals are summed from GitHub release assets and cached for one hour.

The Worker has request observability disabled and does not log request bodies. Cloudflare still processes ordinary network connection metadata to serve requests. The displayed total counts installations that successfully register; clearing AcerCtl's local data creates a new ID, and an installation that never connects cannot be counted.
