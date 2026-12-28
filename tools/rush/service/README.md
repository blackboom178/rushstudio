# The service behind RushStudio

One Cloudflare Pages project (`rushstudio-app`), one D1 database
(`rushstudio-app`) and one KV store for the app file. `worker.js` is all of it.

| Address | What it does |
|---|---|
| `GET /version` | the newest announced version, as the app reads it |
| `GET /get` | its download page: name, size, SHA-256 and a button |
| `GET /RushStudio.apk` | the newest version as one file, for a browser |
| `GET /part/<sha256>/<n>` | one part of it, for the app |
| `GET /news`, `GET /news/pic/<id>` | the newest five pieces of news for Home, and their pictures |
| `GET /ping` | the newest version, news and video in a few bytes, for notifications |
| `POST /share?name=` | keeps one game for 90 days, answers its code and its owner's key |
| `GET /share/<code>`, `/share/<code>/file` | what a shared game is, and the game |
| `POST /share/<code>/stop`, `/report` | its owner takes it back; someone reports it |
| `GET /g/<code>` | the page behind a link: opens the app, or says where to get it |
| `GET /.well-known/assetlinks.json` | lets Android open such links in the app |
| `POST /problem` | keeps one report: its text and the time |
| `POST /count` | adds one to today's counters: `{"new": bool, "once": "32 hex letters"}` |
| `GET /numbers` | the private page with the user count |

**Read reports:** Cloudflare dashboard, Storage & databases, D1,
`rushstudio-app`, table `reports`. Only the owner of the account can open it;
the service has no way to read one from outside. Delete the ones you're done
with: at 3,000 it takes no more. A day takes at most 150, one sender at most 5
in ten minutes, one report at most 2,600 letters.

**Announce a version:** on the private page, under **The app file**, choose the
finished APK. The page reads its version, refuses another app or another signing
key, and sends it up in parts. Nobody sees it until **Show it to everyone**.
Phones then see it within a day.

**Post news:** on the private page, under **News on Home**. A YouTube link is
enough: its title and picture are fetched once and kept here, so phones never
ask YouTube. Apps from build 26 on show it on Home within about three hours.
**Take it down** removes it; phones follow at their next look.

**Require a version:** **Older versions must update** on the same card. Builds
from 25 on then show "Time to update" until they have it, and can carry on if the
download itself fails. Older builds don't know about this and keep working.
**Let older versions work again** takes it back at once.

**Take a version back:** **Take it back** removes the row and the file.

**A download somewhere else:** a row in `release` with `link` (an https address)
and without `part` still works as before: the app opens the page in a browser.

**Shared games:** the private page has a card **Shared games**: how many there
are and which were reported. Three reports from different people hide a game
until you press **It's fine, keep it** or **Delete it**; **Let me look at it**
opens it for an hour, for you to paste its code in the app. A game holds at most
4 MB, one sender can share six in ten minutes, a day takes 400, and all of them
together 600 MB, so the app file and the news always have room. They go after 90
days. Nothing is kept about who shared or opened one.

**Notifications:** phones ask `/ping` about four times a day. The newest video
comes from YouTube's public feed, asked for by the service, never by phones.

**What it can carry:** the free KV plan gives 1 GB and 100,000 reads a day. A
download is about eleven reads, so roughly 9,000 downloads a day. When that runs
out the app says the download isn't answering and nobody is locked out.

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

**Test:** `node --test tools/rush/service/test.mjs`, `games.test.mjs` and `files.test.mjs` (it wants
`miniflare`; set `APK` to a finished app to read a real one). `worker.js` goes up
as the project's `_worker.js`, with the database bound as `DB` and the KV store as
`FILES`.
