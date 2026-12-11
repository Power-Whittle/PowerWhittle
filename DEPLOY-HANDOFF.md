# Deploy: CutCraft crash-report Worker (OS filter, PR #573)

For the myminiapp.dev / Cloudflare project. Matthew asked for this deploy on 2026-11-17 ("Merge all and deploy").

## What to deploy

- **Worker:** `cutcraft-crash-reports`, live at https://cutcraft-crash-reports.mattyax.workers.dev
- **Source:** `services/crash-reports/` in https://github.com/NoobyNull/Cut-Craft at **main, commit `7fb7a5b681cd9981f6ec77f94898f630583b7025`** (PR #573 merged).
- **A ready clone on this PC:** `~/Projects/cutcraft-crash-reports-deploy`. It is already at that commit. `npm ci` and `npm test` have been run there: 36 of 36 pass.

## What changed (only the dashboard; the report API is unchanged)

- The dashboard has a new **from** list beside the date range: Every system / Windows / macOS / Linux, each with its count. It filters the charts and the crash list.
- The "By system" card now shows reports by kind (Windows, macOS, Linux) first, then by exact system.
- The summary endpoint `GET /admin/api/summary` takes an optional `?os=windows|macos|linux`. Any other value means every system.
- The app now sends `os` as for example `Windows 11 23H2 x86_64`, `macOS 14 Sonoma aarch64` or `Debian GNU/Linux 12 x86_64`. If the person switched the computer's details off, it sends just `windows`, `macos` or `linux`. The Worker already accepted any such string, so older Workers keep working too.

Files changed in the Worker: `src/rules.js`, `src/store.js`, `src/index.js`, `src/page.js`, `test/guard.test.js`, `README.md`, `APP-HOOKUP.md`.

## Nothing else to change

- **D1:** no schema change and no migration. It uses the existing `daily.os` column. The binding and the database id in `wrangler.toml` are unchanged.
- **Secrets:** none added or changed (`ADMIN_TOKEN` stays as it is).
- **Cron and variables:** unchanged.

## Deploy

```
cd ~/Projects/cutcraft-crash-reports-deploy/services/crash-reports
git log -1 --format=%H     # expect 7fb7a5b681cd9981f6ec77f94898f630583b7025
npm test                   # expect 36 pass, 0 fail
npx wrangler deploy
```

Wrangler is already signed in on this PC through OAuth.

## Check it worked

1. Open https://cutcraft-crash-reports.mattyax.workers.dev/ and sign in with the security key.
2. Next to "Show: Last 30 days" there should be a **from** list: Every system / Windows / macOS / Linux.
3. Pick one: the tiles, charts and crash list should narrow to it. "By system" should show the kind of system first, then the exact system.

**Do not** send test crash reports to the live service. Use `npm run dev` (`wrangler dev`) to try it locally.

## Rolling back

`npx wrangler rollback` returns to the previous version. Nothing in the data depends on the new version.
