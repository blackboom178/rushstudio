# The service behind RushStudio

One Cloudflare Pages project (`rushstudio-app`) and one D1 database
(`rushstudio-app`). `worker.js` is all of it.

| Address | What it does |
|---|---|
| `GET /version` | the newest announced version, as the app reads it |
| `GET /get` | its download page: name, size, SHA-256 and a button to `link` |
| `POST /problem` | keeps one report: its text and the time |
| `POST /count` | adds one to today's counters: `{"new": bool, "once": "32 hex letters"}` |
| `GET /numbers` | the private page with the user count |

**Read reports:** Cloudflare dashboard, Storage & databases, D1,
`rushstudio-app`, table `reports`. Only the owner of the account can open it;
the service has no way to read one from outside. Delete the ones you're done
with: at 3,000 it takes no more. A day takes at most 150, one sender at most 5
in ten minutes, one report at most 2,600 letters.

**Announce a version:** in the same place, add a row to `release`: `build`
(`tools/android/.build-number`), `version`, `notes` (a few words), `link` (the
https address of the file), `bytes` and `sha256` of the file. While `link` is
empty the app says the version is coming and shows no button. The link can be
changed at any time. Leave `page` empty. Apps see it within a day.

**The numbers:** `days` holds one row a day: `people` who used the app and how
many were `fresh` (counted for the first time). Days are Indian. `once` holds
random numbers for two days so that a message sent twice counts once. Nothing
says who or which phone.

**Open the numbers page:** it has no password. A one-time link
(`/numbers#<48 hex letters>`) opens it in one browser, which then stays signed
in. The page itself makes a link for another device. If every device is lost,
make a link by hand: put 24 random bytes as 48 hex letters after the `#`, and
in D1 run

    INSERT INTO doors VALUES ('<SHA-256 of those 48 letters, in hex>', 'link', unixepoch() + 604800);

`DELETE FROM doors` signs every device out.

**Test:** `node --test tools/rush/service/test.mjs`. `worker.js` goes up as the
project's `_worker.js`, with the database bound as `DB`.
