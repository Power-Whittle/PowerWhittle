# CutCraft crash handler: operations

Quick reference for running the CutCraft crash-report relay. Design and the API in full are in
[README.md](README.md); the client side is in [APP-HOOKUP.md](APP-HOOKUP.md).

## Where everything is

| What | Where |
| --- | --- |
| Dashboard | https://cutcraft-crash-reports.mattyax.workers.dev/ |
| Report endpoint (the app sends here) | `POST https://cutcraft-crash-reports.mattyax.workers.dev/v1/crash` |
| Cloudflare account | "Mattyax@gmail.com's Account", id `1cafa38ccf40c9e1fd60f8a1e16765c8` |
| Worker in the Cloudflare dashboard | https://dash.cloudflare.com/1cafa38ccf40c9e1fd60f8a1e16765c8/workers/services/view/cutcraft-crash-reports/production |
| D1 database | `cutcraft-crash-reports` (id `4c4b6d9c-95b9-4784-8f03-9afa441b5331`, binding `DB`) |
| Source | `services/crash-reports/` in the Cut-Craft repo (GitHub `NoobyNull/Cut-Craft`); local checkout `~/Projects/cutcraft-crash-reports-deploy` |
| App-side URL | `CRASH_SERVICE` in `crates/app/src/app.rs` (line 424) |
| Secret | `ADMIN_TOKEN` (a Worker secret; it only signs in while no security key is registered) |
| Daily clean-up | cron `17 3 * * *` (03:17 UTC) |

It is **not** hosted on myminiapp.dev: `powerwhittle.myminiapp.dev` and `cutcraft-preview.myminiapp.dev` are separate sites.

## Signing in

1. Open the dashboard and touch a registered security key (YubiKey). A password-manager passkey such as Bitwarden also works.
2. A sign-in lasts **12 hours**: it's a `__Host-cc_session` cookie, and only its hash is stored.
3. Keys only work at the `*.workers.dev` address they were registered on. If you move the Worker to a custom domain, you'll have to register them again.

**Lost every key?** Clear the keys and sessions so that the admin token works again, then add new keys from the dashboard:

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --command "DELETE FROM passkeys; DELETE FROM sessions"
```

Keep at least two keys registered so one is a backup.

## Day-to-day triage (dashboard)

Each crash has a status: **New**, **Came back** (a handled crash that was reported again), **GitHub issue**, or **Handled**.

Click a crash to read its example logs (at most 3 per crash), then choose one of:

- **Mark handled and delete logs**: you can add a note such as "fixed in 0.7.9".
- **Draft GitHub issue**: opens a new issue on NoobyNull/Cut-Craft, filled in from the crash. Check it for personal details before you post it. Then paste the issue's URL and choose **Save issue link and delete logs**. Later reports of that crash are only counted.
- **Reopen**, or **Forget this crash completely**. Forgetting also deletes the counts.

The charts show reports per day by version and by system over 7, 30, 90 or 365 days. Refused reports are counted by reason: too big, not JSON, bad fields, not a CutCraft log, no proof of work, network limit, daily limit and install limit.

## Data retention

- Example logs are deleted when a crash is marked handled or linked to an issue, and in any case after `RETAIN_DAYS` (30).
- Daily counts are kept for `STATS_DAYS` (400).
- Install IDs are stored only as salted hashes. IP addresses are never stored, only a hash with a salt that changes daily.

## Tuning limits

Edit `[vars]` in `wrangler.toml`, then deploy:

| Var | Default | Meaning |
| --- | --- | --- |
| `RETAIN_DAYS` | 30 | Delete example logs after this many days |
| `STATS_DAYS` | 400 | Keep daily counts this long |
| `DAILY_LIMIT` | 2000 | Total reports accepted per day |
| `IP_PER_CRASH` | 2 | Reports of one crash per network per day |
| `IP_DAILY` | 10 | Reports per network per day |
| `POW_BITS` | 22 | Proof-of-work difficulty (`0` turns it off: for local runs only) |
| `STRICT_LOG` | on | `0` accepts logs that aren't in CutCraft's layout (for local runs only) |

There is also a fixed limit of one report per install per hour, and anything over 64 KB of log or a 72 KB body is refused.

## Commands

Run these from `services/crash-reports/`. Use Node 22+, and run `npx wrangler login` once first.

```bash
npm install
```

```bash
npm test
```

```bash
npx wrangler deploy
```

```bash
npx wrangler tail cutcraft-crash-reports
```

```bash
npx wrangler secret put ADMIN_TOKEN
```

After a schema change (it only creates what's missing), run this before deploying:

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --file schema.sql
```

Run the clean-up now instead of waiting for the cron: use the dashboard, or sign in and `POST /admin/api/cleanup`.

Local dev (http://localhost:8787; `/__scheduled` runs the clean-up):

```bash
npx wrangler d1 execute cutcraft-crash-reports --local --file schema.sql && echo 'ADMIN_TOKEN=dev-token' > .dev.vars && npm run dev
```

## Useful D1 queries

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --command "SELECT signature, status, count, installs, last_version, last_seen, title FROM crashes ORDER BY last_seen DESC LIMIT 20"
```

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --command "SELECT status, COUNT(*) FROM crashes GROUP BY status"
```

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --command "SELECT day, reason, SUM(count) FROM refusals GROUP BY day, reason ORDER BY day DESC LIMIT 30"
```

```bash
npx wrangler d1 execute cutcraft-crash-reports --remote --command "SELECT name, created_at, last_used_at FROM passkeys"
```

Tables: `crashes`, `samples`, `daily`, `seen`, `senders`, `meta`, `passkeys`, `sessions`,
`challenges`, `ip_counts`, `refusals` (see `schema.sql`).

## Admin API

Every call needs a signed-in session. A request that changes something must come from the dashboard's own origin. While no key is registered, `Authorization: Bearer <ADMIN_TOKEN>` works instead.

- `GET /admin/api/summary?days=30[&os=windows|macos|linux]`
- `GET /admin/api/crashes/<signature>`, `DELETE /admin/api/crashes/<signature>` (forget)
- `POST /admin/api/crashes/<signature>/handled` `{note?}`, `…/issue` `{url}`, `…/reopen`
- `DELETE /admin/api/samples/<id>`, `POST /admin/api/cleanup`
- `GET|POST /admin/api/keys`, `POST /admin/api/keys/options`, `DELETE /admin/api/keys/<id>`
- Sign-in: `GET /auth/status`, `POST /auth/options`, `POST /auth/verify`, `POST /auth/logout`

How the endpoint replies to the app: **202** taken; **400** or **413** don't retry; **429** retry after the `Retry-After` header; **5xx** try later.

## Optional hardening

Put `/` and `/admin/*` behind Cloudflare Access (Zero Trust ▸ Access ▸ Applications) and allow only your email. Leave `/v1/crash` outside it, or the app can't send reports.
