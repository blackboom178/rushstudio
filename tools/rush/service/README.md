# The service behind "Updates and problems"

One Cloudflare Pages project (`rushstudio-app`) and one D1 database
(`rushstudio-app`). It answers two addresses and nothing else:

| Address | What it does |
|---|---|
| `GET /version` | the newest announced version, as the app reads it |
| `POST /problem` | keeps one report: its text and the time |

**Read reports:** Cloudflare dashboard, Storage & databases, D1,
`rushstudio-app`, table `reports`. Only the owner of the account can open it;
the service has no way to read one from outside. Delete the ones you're done
with: at 3,000 it takes no more. A day takes at most 150, one sender at most 5
in ten minutes, one report at most 2,600 letters.

**Announce a version:** in the same place, add a row to `release` with the
build number (`tools/android/.build-number`), the version, a few words, and the
page to get it from (an https address on the same site as the service, or empty
while there is none). Apps see it within a day.

**Test:** `node --test tools/rush/service/test.mjs`. `worker.js` is what runs;
it goes up as the project's `_worker.js`, with the database bound as `DB`.
