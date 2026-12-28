// The small service behind RushStudio: "is there a newer version?", "report a
// problem", "one more person used it today", and a private page with those
// numbers. It runs as a Cloudflare Pages project with one D1 database
// (schema.sql). README.md says how to use it.
//
// It keeps the text of a report and its time, and two counters a day. No
// address, no account, no cookie, nothing about who sent it. Only the private
// page has a cookie: the key of its owner's own browser.
//
// It also holds the app file: in parts, in the KV store FILES. The owner puts a
// new one there from the private page. Nobody gets a byte of it before the
// button "Show it to everyone" is pressed there.
//
// And it holds the news that the app shows on Home. The owner writes it on the
// private page too.
//
// Games people share by link lie in FILES as well, for 90 days, under ten
// random letters. Nothing lists them, and nothing says who shared one.

const MOST_BYTES = 16 * 1024; // of one request
const MOST_LETTERS = 2600; // of one report
const MOST_A_DAY = 150; // reports, from everyone together
const MOST_KEPT = 3000; // reports waiting to be read
const MOST_EACH = 5; // reports from one sender in ten minutes
const TEN_MINUTES = 600;
const COUNTS_EACH = 40; // counts from one sender in ten minutes (a phone company puts many people behind one address)
const COUNTS_A_DAY = 15000; // counts from everyone, which keeps the database inside its free day

const answer = (status, body) =>
	new Response(body === undefined ? null : JSON.stringify(body), {
		status,
		headers: {
			"Content-Type": "application/json; charset=utf-8",
			"Cache-Control": status === 200 ? "public, max-age=300" : "no-store",
			"X-Content-Type-Options": "nosniff",
		},
	});

/** The body as text, or null when it is longer than allowed. */
async function read(request) {
	if (Number(request.headers.get("Content-Length") || 0) > MOST_BYTES) return null;
	const parts = [];
	let size = 0;
	for (const reader = request.body?.getReader(); reader; ) {
		const { done, value } = await reader.read();
		if (done) break;
		size += value.length;
		if (size > MOST_BYTES) {
			await reader.cancel();
			return null;
		}
		parts.push(value);
	}
	const all = new Uint8Array(size);
	let at = 0;
	for (const p of parts) {
		all.set(p, at);
		at += p.length;
	}
	return new TextDecoder().decode(all);
}

const sha = async (text) => new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
const APP = "com.rushverse.rushstudio";
const FILE = "RushStudio.apk";
const PART = 4 * 1024 * 1024; // of the app file. KV takes 25 MiB; a phone that loses its connection loses one part
const MOST_FILE = 200 * 1024 * 1024;
/** SHA-256 of the certificate every real RushStudio is signed with. */
const SIGNED_BY = "23783f885b7d5ca8f357601f5fde4b6e840fd1006e0fa8cbeb79f9c3c4a4991e";

const hex = (bytes) => [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");

/**
 * Has this sender sent a lot just now? Senders fall into 65,536 numbered
 * boxes that change every day, so a box says nothing about who is in it. The
 * box numbers of the last ten minutes are kept, and older ones are deleted.
 * Counts have their own boxes, after the ones for reports.
 */
async function tooOften(request, env, most = MOST_EACH, shelf = 0) {
	let from = request.headers.get("CF-Connecting-IP") || "";
	// A home or phone gets a whole block of long addresses: that is one sender.
	if (from.includes(":")) from = block(from);
	const day = new Date().toISOString().slice(0, 10);
	const hash = await sha(day + " rushstudio " + from);
	const box = shelf * 65536 + hash[0] * 256 + hash[1];
	const [, done] = await env.DB.batch([
		env.DB.prepare("DELETE FROM recent WHERE at < unixepoch() - ?1").bind(TEN_MINUTES),
		env.DB.prepare("INSERT INTO recent (box, at) SELECT ?1, unixepoch() WHERE (SELECT count(*) FROM recent WHERE box = ?1) < ?2").bind(box, most),
	]);
	return done.meta.changes !== 1;
}

/** The first four groups of a long (IPv6) address. */
function block(ip) {
	const [head, tail] = ip.split("::");
	const a = head ? head.split(":") : [];
	const b = tail ? tail.split(":") : [];
	const all = tail === undefined ? a : [...a, ...Array(Math.max(0, 8 - a.length - b.length)).fill("0"), ...b];
	return all.slice(0, 4).map((g) => g.replace(/^0+(?=.)/, "")).join(":");
}

async function problem(request, env) {
	const body = await read(request);
	if (body === null) return answer(413, { error: "too long" });
	let text;
	try {
		text = JSON.parse(body).content;
	} catch {
		return answer(400, { error: "not a report" });
	}
	if (typeof text !== "string") return answer(400, { error: "not a report" });
	text = text.replace(/[\u0000-\u0009\u000b-\u001f\u007f]/g, "").trim();
	if (!text) return answer(400, { error: "empty" });
	if ([...text].length > MOST_LETTERS) return answer(413, { error: "too long" });
	if (await tooOften(request, env)) return answer(429, { error: "too many" });
	const done = await env.DB.prepare(
		"INSERT INTO reports (sent_at, text) SELECT datetime('now'), ?1 " +
			"WHERE (SELECT count(*) FROM reports WHERE sent_at > datetime('now', '-1 day')) < ?2 " +
			"AND (SELECT count(*) FROM reports) < ?3",
	)
		.bind(text, MOST_A_DAY, MOST_KEPT)
		.run();
	return done.meta.changes === 1 ? answer(204) : answer(429, { error: "too many" });
}

/**
 * The newest announced version. `link` is where the file is. The app only
 * opens a page of this same site, so it gets /get, which has a button to it.
 */
async function version(env, origin) {
	const r = await newest(env);
	if (!r) return answer(404, { error: "none yet" });
	const own = r.part > 0;
	const said = { version: r.version, build: r.build, notes: r.notes || "", page: r.page || (own || web(r.link) ? origin + "/get" : null) };
	if (own) {
		said.file = { bytes: r.bytes, sha256: r.sha256, part: r.part, at: `${origin}/part/${r.sha256}/` };
		// Only a version that can be fetched right here can be asked for, and it must satisfy itself.
		if (r.oldest > 0 && r.oldest <= r.build) said.oldest = r.oldest;
	}
	return answer(200, said);
}
const newest = (env) => env.DB.prepare("SELECT version, build, notes, page, link, bytes, sha256, part, oldest FROM release ORDER BY build DESC LIMIT 1").first();
const web = (u) => typeof u === "string" && /^https:\/\/[^\s"'<>\\]+$/.test(u);

/** The page behind "Get it". Its link can be changed in the database at any time. */
async function get(env) {
	const r = await newest(env);
	const own = r?.part > 0;
	if (!r || (!own && !web(r.link))) return page({ title: "Download", body: `<div class="card"><h2>The new version isn't out yet</h2><p class="dim">Come back a little later.</p></div>` }, 404);
	const link = own ? "/" + FILE : r.link;
	const site = own ? "" : new URL(r.link).hostname.replace(/^www\./, "");
	const size = r.bytes > 0 ? `${(r.bytes / 1e6).toFixed(1)} MB` : "";
	const mark = /^[0-9a-f]{64}$/.test(r.sha256 || "") ? r.sha256 : "";
	return page({
		title: "Download",
		body: `<div class="card hero"><small>For Android 9 or newer</small><h2 class="big">Version ${safe(r.version)}</h2><small>Build ${Number(r.build)}${size && `, ${size}`}</small>${r.notes ? `<p>${safe(r.notes)}</p>` : ""}</div>
<a class="btn main" rel="noreferrer" href="${safe(link)}">${own ? "Download" : `Get it from ${safe(site)}`}</a>
<div class="card"><h2>Installing it</h2><ol><li>Download the file${size && `. It's ${size}`}.</li><li>Open it. Android may ask you to allow installing from your browser.</li><li>Tap Update, or Install. Your games stay where they are.</li></ol><p class="dim">Don't uninstall the app you have, because that deletes the games on your phone.</p></div>
${mark && `<div class="card"><h2>Is it the real file?</h2><p class="dim">Android only updates RushStudio with a file that has our signature. If it refuses, don't install that file.</p><p class="dim">To check the download itself, compare its SHA-256 with this:</p><div class="link">${mark}</div></div>`}`,
	});
}

// ── The app file ────────────────────────────────────────────────────────────

const partsOf = (r) => Math.ceil(r.bytes / r.part);
const key = (sha256, n) => `${sha256}/${n}`;
/** One part of the file. What it holds never changes, so Cloudflare keeps it near its readers. */
const fetchPart = (env, sha256, n, type) => env.FILES.get(key(sha256, n), { type, cacheTtl: 86400 });

/** Is this file one that everyone may have? (Or its owner is asking.) */
async function known(request, env, sha256) {
	const shown = await env.DB.prepare("SELECT 1 AS ok FROM release WHERE sha256 = ?1 AND part > 0").bind(sha256).first();
	if (shown) return true;
	return !!(await mayRead(request, env)) && !!(await env.DB.prepare("SELECT 1 AS ok FROM drafts WHERE sha256 = ?1").bind(sha256).first());
}

/** `/part/<sha256 of the whole file>/<number>`: what the app fetches. */
async function part(request, env, sha256, n) {
	if (!(await known(request, env, sha256))) return answer(404, { error: "nothing here" });
	const body = await fetchPart(env, sha256, n, "stream");
	if (!body) return answer(404, { error: "nothing here" });
	return new Response(body, { headers: { "Content-Type": "application/octet-stream", "Cache-Control": "private, max-age=3600", "X-Content-Type-Options": "nosniff" } });
}

/** "bytes=5-", "bytes=5-9" or "bytes=-5" as [first, last]. Null: no such range. */
function range(text, bytes) {
	const m = /^bytes=(\d*)-(\d*)$/.exec(text);
	if (!m || (!m[1] && !m[2])) return undefined;
	const from = m[1] ? Number(m[1]) : Math.max(0, bytes - Number(m[2]));
	const to = m[1] && m[2] ? Math.min(Number(m[2]), bytes - 1) : bytes - 1;
	return from <= to && from < bytes ? [from, to] : null;
}

/** The whole file as one download, for people without an app that can fetch it itself. */
async function whole(request, env, ctx) {
	const r = await newest(env);
	if (!r || !(r.part > 0)) return answer(404, { error: "none yet" });
	const head = {
		"Content-Type": "application/vnd.android.package-archive",
		"Content-Disposition": `attachment; filename="RushStudio-${r.version.replace(/[^\w.-]/g, "")}-${Number(r.build)}.apk"`,
		"Accept-Ranges": "bytes",
		ETag: `"${r.sha256}"`,
		"Cache-Control": "private, no-cache",
		"X-Content-Type-Options": "nosniff",
	};
	const asked = request.headers.get("Range");
	const same = [null, undefined, head.ETag].includes(request.headers.get("If-Range"));
	const cut = asked && same ? range(asked, r.bytes) : undefined;
	if (cut === null) return new Response(null, { status: 416, headers: { "Content-Range": `bytes */${r.bytes}` } });
	const [from, to] = cut || [0, r.bytes - 1];
	const size = to - from + 1;
	if (cut) head["Content-Range"] = `bytes ${from}-${to}/${r.bytes}`;
	if (request.method === "HEAD") return new Response(null, { status: cut ? 206 : 200, headers: { ...head, "Content-Length": String(size) } });
	const { readable, writable } = new FixedLengthStream(size);
	const pour = async () => {
		try {
			for (let n = Math.floor(from / r.part); n <= Math.floor(to / r.part); n++) {
				const [a, b] = [n * r.part, Math.min((n + 1) * r.part, r.bytes)];
				if (a >= from && b <= to + 1) {
					const body = await fetchPart(env, r.sha256, n, "stream");
					if (!body) throw new Error("a part is missing");
					await body.pipeTo(writable, { preventClose: true, preventAbort: true });
				} else {
					const body = await fetchPart(env, r.sha256, n, "arrayBuffer");
					if (!body) throw new Error("a part is missing");
					const w = writable.getWriter();
					await w.write(new Uint8Array(body, Math.max(from, a) - a, Math.min(to + 1, b) - Math.max(from, a)));
					w.releaseLock();
				}
			}
			await writable.close();
		} catch (e) {
			await writable.abort(e).catch(() => {});
		}
	};
	ctx.waitUntil(pour());
	return new Response(readable, { status: cut ? 206 : 200, headers: head });
}

/**
 * The owner's browser sends a new app file: first what it is, then its parts,
 * then "whole". Answers are JSON. Everything here is behind the private page.
 */
async function upload(request, env, what) {
	const q = new URL(request.url).searchParams;
	const sha256 = q.get("sha256") || "";
	if (!/^[0-9a-f]{64}$/.test(sha256)) return answer(400, { error: "not a file" });
	if (what === "new") {
		const [build, bytes, name] = [Number(q.get("build")), Number(q.get("bytes")), q.get("version") || ""];
		if (!Number.isSafeInteger(build) || build < 1 || !Number.isSafeInteger(bytes) || bytes < 1000 || bytes > MOST_FILE || !/^[\w.-]{1,24}$/.test(name)) return answer(400, { error: "not a file" });
		const last = await newest(env);
		if (last && build <= last.build) return answer(409, { error: `That's build ${build}. Build ${last.build} is already out.` });
		await dropDrafts(env, sha256);
		await env.DB.prepare("INSERT INTO drafts (sha256, build, version, bytes, part, at) VALUES (?1, ?2, ?3, ?4, ?5, unixepoch()) ON CONFLICT (sha256) DO UPDATE SET whole = 0").bind(sha256, build, name, bytes, PART).run();
		return answer(200, { part: PART });
	}
	const d = await env.DB.prepare("SELECT * FROM drafts WHERE sha256 = ?1").bind(sha256).first();
	if (!d) return answer(404, { error: "start again" });
	if (what === "whole") {
		await env.DB.prepare("UPDATE drafts SET whole = 1 WHERE sha256 = ?1").bind(sha256).run();
		return answer(200, { ok: true });
	}
	const n = Number(q.get("n"));
	if (!/^\d{1,3}$/.test(q.get("n") || "") || n >= partsOf(d)) return answer(400, { error: "no such part" });
	const body = await request.arrayBuffer();
	if (body.byteLength !== Math.min(d.part, d.bytes - n * d.part)) return answer(400, { error: "that part isn't whole" });
	await env.FILES.put(key(sha256, n), body);
	return answer(200, { ok: true });
}

const remove = (env, r) => Promise.all(Array.from({ length: partsOf(r) }, (_, n) => env.FILES.delete(key(r.sha256, n))));

/** Files that were put here and never shown go, except `but`. */
async function dropDrafts(env, but = "") {
	const { results } = await env.DB.prepare("SELECT * FROM drafts WHERE sha256 <> ?1 LIMIT 3").bind(but).all();
	for (const d of results) {
		// (The same file may be out already.)
		if (!(await env.DB.prepare("SELECT 1 AS ok FROM release WHERE sha256 = ?1").bind(d.sha256).first())) await remove(env, d);
		await env.DB.prepare("DELETE FROM drafts WHERE sha256 = ?1").bind(d.sha256).run();
	}
}

/** The uploaded file becomes the newest version. The one before stays for people in the middle of it. */
async function show(env, notes) {
	const d = await env.DB.prepare("SELECT * FROM drafts WHERE whole = 1 ORDER BY at DESC LIMIT 1").first();
	if (!d) return;
	notes = notes.replace(/[\u0000-\u001f\u007f]+/g, " ").trim().slice(0, 150);
	await env.DB.batch([
		env.DB.prepare("INSERT INTO release (build, version, notes, bytes, sha256, part) SELECT ?1, ?2, ?3, ?4, ?5, ?6 WHERE NOT EXISTS (SELECT 1 FROM release WHERE build >= ?1)").bind(d.build, d.version, notes, d.bytes, d.sha256, d.part),
		env.DB.prepare("DELETE FROM drafts WHERE sha256 = ?1").bind(d.sha256),
	]);
	const { results } = await env.DB.prepare("SELECT build, sha256, bytes, part FROM release WHERE part > 0 ORDER BY build DESC LIMIT 1 OFFSET 2").all();
	for (const r of results) {
		await remove(env, r);
		await env.DB.prepare("UPDATE release SET part = NULL WHERE build = ?1").bind(r.build).run();
	}
}

// ── News ────────────────────────────────────────────────────────────────────

const NEWS_SHOWN = 5;
const NEWS_KEPT = 30;
const MOST_PICTURE = 600 * 1024;

/** What the app reads for Home, newest first. */
async function news(env, origin) {
	const { results } = await env.DB.prepare("SELECT id, title, text, link, picture, at FROM news ORDER BY id DESC LIMIT ?1").bind(NEWS_SHOWN).all();
	return answer(200, { news: results.map((n) => ({ id: n.id, title: n.title, text: n.text || undefined, link: n.link || undefined, picture: n.picture ? `${origin}/news/pic/${n.id}` : undefined, at: n.at })) });
}

async function newsPicture(env, id) {
	const body = await env.FILES.get("news/" + id, { type: "stream", cacheTtl: 86400 });
	if (!body) return answer(404, { error: "nothing here" });
	return new Response(body, { headers: { "Content-Type": "image/jpeg", "Cache-Control": "public, max-age=86400", "X-Content-Type-Options": "nosniff" } });
}

/** The eleven letters that name a YouTube video, or null. */
function videoOf(link) {
	let u;
	try {
		u = new URL(link);
	} catch {
		return null;
	}
	const at = u.hostname.replace(/^(www|m)\./, "");
	const id = at === "youtu.be" ? u.pathname.slice(1) : at === "youtube.com" ? (u.pathname === "/watch" ? u.searchParams.get("v") : /^\/(?:shorts|live)\/([^/]+)/.exec(u.pathname)?.[1]) : null;
	return /^[\w-]{11}$/.test(id || "") ? id : null;
}

/** A video's own title and picture, from YouTube. Either may be missing. */
async function about(id) {
	const get = (u) => fetch(u, { signal: AbortSignal.timeout(8000) }).then((r) => (r.ok ? r : null)).catch(() => null);
	const [said, big] = await Promise.all([get(`https://www.youtube.com/oembed?format=json&url=${encodeURIComponent("https://www.youtube.com/watch?v=" + id)}`), get(`https://i.ytimg.com/vi/${id}/maxresdefault.jpg`)]);
	const title = said ? (await said.json().catch(() => null))?.title : "";
	for (const r of [big, big ? null : await get(`https://i.ytimg.com/vi/${id}/mqdefault.jpg`)]) {
		const b = r && new Uint8Array(await r.arrayBuffer());
		if (b?.length > 1000 && b.length <= MOST_PICTURE && b[0] === 0xff && b[1] === 0xd8) return { title, picture: b };
	}
	return { title };
}

/** Puts one piece of news out. Answers a word for the page: why not, or "out". */
async function publish(env, form) {
	const words = (k, most) => [...(form.get(k) || "").replace(/[\u0000-\u001f\u007f]+/g, " ").trim()].slice(0, most).join("");
	const link = words("link", 400);
	if (link && !web(link)) return "link";
	const id = link && videoOf(link);
	const from = id ? await about(id) : {};
	const title = words("title", 80) || [...String(from.title || "").trim()].slice(0, 80).join("");
	if (!title) return "title";
	const row = await env.DB.prepare("INSERT INTO news (title, text, link, picture, at) VALUES (?1, ?2, ?3, 0, unixepoch()) RETURNING id").bind(title, words("text", 240), link).first();
	if (from.picture) {
		// The picture is there before the app is told about it.
		await env.FILES.put("news/" + row.id, from.picture);
		await env.DB.prepare("UPDATE news SET picture = 1 WHERE id = ?1").bind(row.id).run();
	}
	const { results } = await env.DB.prepare("SELECT id FROM news ORDER BY id DESC LIMIT 5 OFFSET ?1").bind(NEWS_KEPT).all();
	for (const old of results) await unpost(env, old.id);
	return "out";
}

async function unpost(env, id) {
	const r = await env.DB.prepare("DELETE FROM news WHERE id = ?1 RETURNING picture").bind(id).first();
	if (r?.picture) await env.FILES.delete("news/" + id);
}

// ── What a phone looks at for its notifications ─────────────────────────────

const CHANNEL = "UC2CHfG5si-u3ONFhpgBTq6A"; // Rushverse on YouTube

/** The newest video on the channel, from YouTube's own public feed. Asked for once in half an hour, by us and not by phones. */
async function newestVideo() {
	try {
		const r = await fetch("https://www.youtube.com/feeds/videos.xml?channel_id=" + CHANNEL, { signal: AbortSignal.timeout(6000), cf: { cacheTtl: 1800, cacheEverything: true } });
		if (!r.ok) return undefined;
		const first = /<entry>([\s\S]*?)<\/entry>/.exec((await r.text()).slice(0, 200000))?.[1] || "";
		const get = (tag) => new RegExp(`<${tag}>([^<]*)</${tag}>`).exec(first)?.[1] || "";
		const id = get("yt:videoId");
		const at = Math.floor(Date.parse(get("published")) / 1000);
		const plain = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'", apos: "'" };
		const title = get("title").replace(/&(amp|lt|gt|quot|#39|apos);/g, (_, n) => plain[n]).replace(/[\u0000-\u001f\u007f]+/g, " ").trim();
		return /^[\w-]{11}$/.test(id) && at > 0 ? { id, at, title: [...title].slice(0, 120).join("") } : undefined;
	} catch {
		return undefined;
	}
}

/** The newest version, piece of news and video, in a few bytes. */
async function ping(env) {
	const [r, n, video] = [await newest(env), await env.DB.prepare("SELECT id, title, text, link FROM news ORDER BY id DESC LIMIT 1").first(), await newestVideo()];
	const own = r?.part > 0;
	// News about that very video would say it twice.
	const twice = n && video && n.link && videoOf(n.link) === video.id;
	return answer(200, {
		build: own ? r.build : 0,
		version: own ? r.version : "",
		notes: own ? r.notes || "" : "",
		news: n && !twice ? { id: n.id, title: n.title, text: n.text } : undefined,
		video,
	});
}

// ── Games shared by link ────────────────────────────────────────────────────
//
// The free plan holds 1 GB and takes 1,000 writes a day, and the app file and
// the news need some of both. So there are limits, and "full" is an answer.

const GAME_BYTES = 4 * 1024 * 1024;
const GAMES_EACH = 6; // from one sender in ten minutes
const GAMES_A_DAY = 400;
const GAMES_KEPT = 3000;
const GAMES_BYTES = 600 * 1024 * 1024; // all of them together
const GAME_DAYS = 90;
const ENOUGH_REPORTS = 3; // from different senders: it's out of sight until the owner has looked
const LETTERS = "abcdefghijkmnpqrstuvwxyz23456789"; // 32 of them, none that looks like another
const CODE = /^[a-z0-9]{10}$/;

const gameKey = (code) => "game/" + code;
const newCode = () => [...crypto.getRandomValues(new Uint8Array(10))].map((b) => LETTERS[b & 31]).join("");
const game = (env, code) => env.DB.prepare("SELECT code, name, bytes, at, hidden FROM games WHERE code = ?1 AND until > unixepoch()").bind(code).first();

async function shareGame(request, env) {
	const name = [...(new URL(request.url).searchParams.get("name") || "").replace(/[\u0000-\u001f\u007f<>]+/g, " ").trim()].slice(0, 48).join("");
	const size = Number(request.headers.get("Content-Length") || 0);
	if (!name) return answer(400, { error: "no name" });
	if (size > GAME_BYTES) return answer(413, { error: "too big" });
	const room = await env.DB.prepare("SELECT count(*) AS n, coalesce(sum(bytes), 0) AS bytes, coalesce(sum(at > unixepoch() - 86400), 0) AS today FROM games WHERE until > unixepoch()").first();
	if (room.n >= GAMES_KEPT || room.bytes + GAME_BYTES > GAMES_BYTES || room.today >= GAMES_A_DAY) return answer(507, { error: "full" });
	if (await tooOften(request, env, GAMES_EACH, 2)) return answer(429, { error: "too many" });
	const body = new Uint8Array(await request.arrayBuffer());
	if (body.length > GAME_BYTES) return answer(413, { error: "too big" });
	// A Roblox place starts with these letters. What is in it is looked at on the phone that opens it.
	if (body.length < 64 || new TextDecoder("latin1").decode(body.subarray(0, 8)) !== "<roblox!") return answer(400, { error: "not a game" });
	const [code, owner] = [newCode(), secret()];
	await env.FILES.put(gameKey(code), body, { expirationTtl: GAME_DAYS * 86400 });
	const row = await env.DB.prepare("INSERT INTO games (code, name, bytes, mark, at, until) VALUES (?1, ?2, ?3, ?4, unixepoch(), unixepoch() + ?5) RETURNING until").bind(code, name, body.length, hex(await sha(owner)), GAME_DAYS * 86400).first();
	await env.DB.batch([env.DB.prepare("DELETE FROM games WHERE until <= unixepoch()"), env.DB.prepare("DELETE FROM game_reports WHERE code NOT IN (SELECT code FROM games)")]);
	return new Response(JSON.stringify({ code, key: owner, until: row.until }), { headers: { "Content-Type": "application/json; charset=utf-8", "Cache-Control": "no-store" } });
}

const gone = () => answer(404, { error: "nothing here" });
/** 0: anyone may open it. 1: reported. A time: the owner is looking at it, so it's there until then. -1: it was looked at. */
const away = (g) => !g || (g.hidden > 0 && g.hidden < Date.now() / 1000);

async function aboutGame(env, code) {
	const g = await game(env, code);
	return !away(g) ? new Response(JSON.stringify({ name: g.name, bytes: g.bytes, at: g.at }), { headers: { "Content-Type": "application/json; charset=utf-8", "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" } }) : gone();
}

async function gameFile(env, code) {
	const g = await game(env, code);
	const body = !away(g) && (await env.FILES.get(gameKey(code), { type: "stream", cacheTtl: 3600 }));
	if (!body) return gone();
	await env.DB.prepare("UPDATE games SET opens = opens + 1 WHERE code = ?1").bind(code).run();
	return new Response(body, { headers: { "Content-Type": "application/octet-stream", "Content-Disposition": 'attachment; filename="game.rbxl"', "Content-Length": String(g.bytes), "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" } });
}

async function dropGame(env, code) {
	await env.FILES.delete(gameKey(code));
	await env.DB.batch([env.DB.prepare("DELETE FROM games WHERE code = ?1").bind(code), env.DB.prepare("DELETE FROM game_reports WHERE code = ?1").bind(code)]);
}

/** Its owner takes it back: only who has the key from when it was shared. */
async function stopGame(request, env, code) {
	let owner;
	try {
		owner = JSON.parse(await read(request)).key;
	} catch {}
	if (typeof owner !== "string" || !/^[0-9a-f]{48}$/.test(owner)) return answer(400, { error: "no key" });
	const g = await env.DB.prepare("SELECT 1 AS ok FROM games WHERE code = ?1 AND mark = ?2").bind(code, hex(await sha(owner))).first();
	if (!g) return gone();
	await dropGame(env, code);
	return answer(204);
}

/** Someone says a game is not all right. One sender counts once for one game. */
async function reportGame(request, env, code) {
	if (await tooOften(request, env, MOST_EACH, 3)) return answer(429, { error: "too many" });
	if (!(await game(env, code))) return gone();
	let from = request.headers.get("CF-Connecting-IP") || "";
	if (from.includes(":")) from = block(from);
	const who = hex((await sha(`${code} rushstudio ${from}`)).subarray(0, 4)); // says nothing without knowing both
	await env.DB.batch([
		env.DB.prepare("INSERT OR IGNORE INTO game_reports (code, who) VALUES (?1, ?2)").bind(code, who),
		// (Once the owner of this site said it's fine, `hidden` is -1, and it stays.)
		env.DB.prepare("UPDATE games SET hidden = 1 WHERE code = ?1 AND hidden = 0 AND (SELECT count(*) FROM game_reports WHERE code = ?1) >= ?2").bind(code, ENOUGH_REPORTS),
	]);
	return answer(204);
}

/** The page behind a link: opens the app, or says where to get it. */
async function gamePage(env, code) {
	const g = await game(env, code);
	if (away(g)) return page({ title: "Shared game", body: `<div class="card"><h2>This game isn't shared any more</h2><p class="dim">Links stop working after 90 days, or when their owner takes them back.</p></div>` }, 404);
	// Android opens the app with this, or the download page when it isn't there.
	const way = `intent://g/${code}#Intent;scheme=rushstudio;package=${APP};S.browser_fallback_url=${encodeURIComponent("https://rushstudio-app.pages.dev/get")};end`;
	return page({
		title: "Shared game",
		body: `<div class="card hero"><small>Someone shared a game with you</small><h2 class="big">${safe(g.name)}</h2><small>${g.bytes >= 1e6 ? (g.bytes / 1e6).toFixed(1) + " MB" : Math.max(1, Math.round(g.bytes / 1e3)) + " KB"}</small><p>Open it in RushStudio, play it, and make your own version.</p></div>
<a class="btn main" href="${way}">Open in RushStudio</a>
<a class="btn" href="/get">Get RushStudio for Android</a>
<div class="card"><h2>Good to know</h2><p class="dim">A person made this game, not Rushverse. RushStudio keeps its scripts away from the internet, and scripts that look unsafe start switched off. If something in it is wrong, use Report this game in the app.</p></div>`,
	});
}

/** Lets Android open these links right in the app (it reads this once, when the app is installed). */
const assetLinks = () =>
	answer(200, [{ relation: ["delegate_permission/common.handle_all_urls"], target: { namespace: "android_app", package_name: APP, sha256_cert_fingerprints: [SIGNED_BY.toUpperCase().match(/../g).join(":")] } }]);

/** The owner's card for shared games: how many there are, and the ones people reported. */
async function games(env) {
	const all = await env.DB.prepare("SELECT count(*) AS n, coalesce(sum(bytes), 0) AS bytes, coalesce(sum(opens), 0) AS opens FROM games WHERE until > unixepoch()").first();
	const { results } = await env.DB.prepare("SELECT g.code, g.name, g.hidden, g.opens, count(*) AS reports FROM games g JOIN game_reports r ON r.code = g.code WHERE g.until > unixepoch() AND g.hidden >= 0 GROUP BY g.code ORDER BY g.hidden DESC, reports DESC LIMIT 20").run();
	const one = (g) =>
		`<hr><p><b>${safe(g.name)}</b></p><p class="dim">${Number(g.reports)} ${g.reports === 1 ? "report" : "reports"}, opens: ${nice(g.opens)}${away(g) ? ". Hidden until you decide" : ""}</p>${away(g) ? `<form method="post"><input type="hidden" name="code" value="${g.code}"><button class="btn" name="do" value="look">Let me look at it</button></form>` : `<p class="dim">To look at it, paste this in the app under Projects, Open a shared game${g.hidden ? ", within the hour" : ""}: <b>${g.code}</b></p>`}<form method="post"><input type="hidden" name="code" value="${g.code}"><button class="btn" name="do" value="dropgame">Delete it</button><button class="btn" name="do" value="fine">It's fine, keep it</button></form>`;
	return `<div class="card" id="games"><h2>Shared games: ${nice(all.n)}</h2><p class="dim">${(all.bytes / 1e6).toFixed(1)} MB of ${GAMES_BYTES / 1048576} MB, opens: ${nice(all.opens)}. A game goes after ${GAME_DAYS} days. When ${ENOUGH_REPORTS} people report one, nobody can open it until you decide here.</p>${results.length ? results.map(one).join("") : `<p class="dim">Nobody reported one.</p>`}</div>`;
}

const safe = (t) => String(t).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

// ── Counting ────────────────────────────────────────────────────────────────

/** Today where the numbers are read: India, five and a half hours ahead. */
const TODAY = "date('now', '+330 minutes')";

/**
 * One phone used RushStudio today: {"new": bool, "once": "32 hex letters"}.
 * `once` is a random number the phone made for this one count. It is kept for
 * two days, only so that a message sent twice counts once.
 */
async function count(request, env) {
	const body = await read(request);
	let m;
	try {
		m = JSON.parse(body);
	} catch {}
	if (!m || typeof m.new !== "boolean" || typeof m.once !== "string" || !/^[0-9a-f]{32}$/.test(m.once)) return answer(400, { error: "not a count" });
	if (await tooOften(request, env, COUNTS_EACH, 1)) return answer(429, { error: "too many" });
	const [, seen] = await env.DB.batch([
		env.DB.prepare(`DELETE FROM once WHERE day < date('now', '+330 minutes', '-1 day')`),
		env.DB.prepare(`INSERT OR IGNORE INTO once (n, day) SELECT ?1, ${TODAY} WHERE (SELECT coalesce(max(people), 0) FROM days WHERE day = ${TODAY}) < ?2`).bind(m.once, COUNTS_A_DAY),
	]);
	if (seen.meta.changes === 1) {
		await env.DB.prepare(`INSERT INTO days (day, people, fresh) VALUES (${TODAY}, 1, ?1) ON CONFLICT (day) DO UPDATE SET people = people + 1, fresh = fresh + ?1`)
			.bind(m.new ? 1 : 0)
			.run();
	}
	return answer(204);
}

// ── The private page ────────────────────────────────────────────────────────
//
// There is no password. A one-time link opens the page in one browser, which
// then keeps a key of its own. Both are long random numbers, and the database
// holds only their fingerprints: `doors.kind` is 'link' or 'browser'.

const BROWSER_DAYS = 400;
const COOKIE = "__Host-rush";

const secret = () => hex(crypto.getRandomValues(new Uint8Array(24)));
const cookie = (key, days) => `${COOKIE}=${key}; Path=/; Max-Age=${days * 86400}; Secure; HttpOnly; SameSite=Lax`;

async function mayRead(request, env) {
	const key = (request.headers.get("Cookie") || "").match(/(?:^|;\s*)__Host-rush=([0-9a-f]{48})(?:;|$)/)?.[1];
	if (!key) return null;
	const mark = hex(await sha(key));
	return (await env.DB.prepare("SELECT 1 AS ok FROM doors WHERE mark = ?1 AND kind = 'browser' AND until > unixepoch()").bind(mark).first()) ? mark : null;
}
const add = (env, mark, kind, days) => env.DB.prepare("INSERT INTO doors (mark, kind, until) VALUES (?1, ?2, unixepoch() + ?3)").bind(mark, kind, days * 86400);

/** A button on the page itself was pressed, not a form on someone else's. */
const fromHere = (request, origin) => request.headers.get("Origin") === origin;

async function open(request, env, origin) {
	const word = (await read(request))?.match(/^key=([0-9a-f]{48})$/)?.[1];
	if (!word || !fromHere(request, origin)) return page(shut("This link doesn't work."), 403);
	const used = await env.DB.prepare("DELETE FROM doors WHERE mark = ?1 AND kind = 'link' AND until > unixepoch()").bind(hex(await sha(word))).run();
	if (used.meta.changes !== 1) return page(shut("This link was already used, or it's too old."), 403);
	const key = secret();
	await env.DB.batch([env.DB.prepare("DELETE FROM doors WHERE until <= unixepoch()"), add(env, hex(await sha(key)), "browser", BROWSER_DAYS)]);
	return new Response(null, { status: 303, headers: { Location: "/numbers", "Set-Cookie": cookie(key, BROWSER_DAYS), "Cache-Control": "no-store" } });
}

async function numbers(request, env, origin, post) {
	const mark = await mayRead(request, env);
	if (!mark) return page(shut(), 200);
	let link = "";
	if (post) {
		if (!fromHere(request, origin)) return page(shut(), 403);
		const what = await read(request);
		const form = new URLSearchParams(what || "");
		const act = form.get("do");
		if (["show", "drop", "back", "must", "may"].includes(act)) {
			if (act === "show") await show(env, form.get("notes") || "");
			if (act === "drop") await dropDrafts(env);
			const build = Number(form.get("build"));
			// Taking a version back: phones see the one before it again.
			if (act === "back") {
				const r = await env.DB.prepare("DELETE FROM release WHERE build = ?1 AND part > 0 RETURNING sha256, bytes, part").bind(build).first();
				if (r) await remove(env, r);
			}
			if (act === "must") await env.DB.prepare("UPDATE release SET oldest = build WHERE build = ?1 AND part > 0").bind(build).run();
			if (act === "may") await env.DB.prepare("UPDATE release SET oldest = NULL WHERE build = ?1").bind(build).run();
			return new Response(null, { status: 303, headers: { Location: "/numbers#app", "Cache-Control": "no-store" } });
		}
		if ((act === "dropgame" || act === "fine" || act === "look") && CODE.test(form.get("code") || "")) {
			if (act === "dropgame") await dropGame(env, form.get("code"));
			else if (act === "fine") await env.DB.prepare("UPDATE games SET hidden = -1 WHERE code = ?1").bind(form.get("code")).run();
			else await env.DB.prepare("UPDATE games SET hidden = unixepoch() + 3600 WHERE code = ?1 AND hidden > 0").bind(form.get("code")).run();
			return new Response(null, { status: 303, headers: { Location: "/numbers#games", "Cache-Control": "no-store" } });
		}
		if (act === "post" || act === "unpost") {
			const said = act === "post" ? await publish(env, form) : (await unpost(env, Number(form.get("id"))), "gone");
			return new Response(null, { status: 303, headers: { Location: `/numbers?news=${said}#news`, "Cache-Control": "no-store" } });
		}
		if (what === "do=leave") {
			await env.DB.prepare("DELETE FROM doors WHERE mark = ?1").bind(mark).run();
			return new Response(null, { status: 303, headers: { Location: "/numbers", "Set-Cookie": cookie("", 0), "Cache-Control": "no-store" } });
		}
		if (what === "do=link") {
			const word = secret();
			await add(env, hex(await sha(word)), "link", 1).run();
			link = `${origin}/numbers#${word}`;
		}
	}
	const [out, draft] = [await newest(env), await env.DB.prepare("SELECT * FROM drafts WHERE whole = 1 ORDER BY at DESC LIMIT 1").first()];
	const [days, all, reports, now, out5] = await env.DB.batch([
		env.DB.prepare(`WITH RECURSIVE d(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM d WHERE n < 29)
			SELECT date('now', '+330 minutes', '-' || n || ' days') AS day,
			coalesce((SELECT people FROM days WHERE day = date('now', '+330 minutes', '-' || n || ' days')), 0) AS people,
			coalesce((SELECT fresh FROM days WHERE day = date('now', '+330 minutes', '-' || n || ' days')), 0) AS fresh FROM d ORDER BY n DESC`),
		env.DB.prepare("SELECT coalesce(sum(fresh), 0) AS total, min(day) AS since FROM days"),
		env.DB.prepare("SELECT count(*) AS n FROM reports"),
		env.DB.prepare("SELECT strftime('%H:%M', 'now', '+330 minutes') AS at"),
		env.DB.prepare("SELECT id, title, link, picture, date(at, 'unixepoch', '+330 minutes') AS day FROM news ORDER BY id DESC LIMIT ?1").bind(NEWS_SHOWN),
	]);
	return page(sheet(days.results, all.results[0], reports.results[0].n, now.results[0].at, link, app(out, draft) + writing(out5.results, new URL(request.url).searchParams.get("news")) + (await games(env))));
}

const LOGO = "data:image/webp;base64,UklGRpQEAABXRUJQVlA4WAoAAAAQAAAAUwAAUwAAQUxQSIsBAAARb6C4bSQ1t889ZmaIiADLPrZANw8ua0DRtkmRU2FmS3OAMCg+AilO7LpI1qvCoDYnYHAMbkkxdJ0mk+quP2Qj+u/IbRtJomef9KmrUnkDWeLNBB+ihjn+dL42VEyK9J1GWcxToMWVd2LYmvisW8FEmJ0SKnUwmWfHXJbZP+fZOZe2j41ZVmSnSHbPqgzLRayMWJPR2hassjoVX6X0Fr/oZUBK/N4RWv2yCDv+ZcGQlH66wagRrgZdXMB49v8D+2MfpYroA6XTVwkrzKGcUaNBiRf1MiwlKzjl+zhVNzg1HzidCZzRFM5iBmc7i7OTx7ks4DwjGZw4Ev/r+Zn38WeuN+RqR+4g5K5E7nRk90B2JGSXQ3ZOZDdGdnjkqQE8iZCnG/LERJ7CyJMdOC0gJxDkVIOclIDTF3KiQ06JwMnzG6ZZooy6cZBgUqtMQvc6wyRqzKruYZGMJvKKjllKtkzmnZ9lZM9E2E2olFzinRiHRjBbTI7pO43KngItpIg3E3yIGub40/nakK2CAABWUDgg4gIAANAQAJ0BKlQAVAA+wVakTiekJ6Ip0Xsw8BgJSI7kC1yGhW7cDncsgr6YZHFbl9XG3nvCYcIrjoVD1WaEMgo3XCcy1q3bCfehc2z0SRvKOOuat+AgHdu964t43Rf1K/BJHooXp/bTbFcnPu0q7K8UV479DHBGRnsEGoZ7sNx7q+ugYrDkkbFpqpLnTUEfbJYQAP78R1omJjtU/m1Qv0N16zYppnwCcNKlkjKL8KOdzPu1Pc0P4fMehtfGCvYRefhJjFTnuiBizMUtSPuomnXegwbfMCQrs1D9DUMmx6R7Yrt+/LLkEU2do978h+w0TiA43fYZnZrFbdxmD16GvC1mQCtlPORM88N14wZBB4gjALPu/aXMsg4Fn//xrLcKJNNA5MEVZH2SqbsPsGtMy4nNUaDotlBjs5mzd390KRTtFFkRBcRSpgFvKXzX2W1OlWfJuiiKvE1C7ukqtYpzijzn1q49+ySjAIiOsjbe6KSelCYAjOUady+B/SvSqfgVDkl1TM/CFIIq8FmnLSctRLpdMZlnZqHTB5gik0ml330MiKwW7b6/jTvHI2kg5BjGyxBoECfjd8MJU3+4b+i7rlNWIr6xD31frUzyq79g39LZzsbVHxaDrx24k6GPtb8syGxFkQrLBR2axeozfqjozX4Km9QYyV7oSMt2PibluhvJa+5Q/7Sn6E26HlxfKnt6gsrSSDggtPgrGMyLbMXpwaRM3bHxIur9XtVsM+dVzTeBs6YUdKXSAv2P+4u8/QhCgUeRQ7nl6aJ8WZKfowM+J6DV/T/kxQfPmwd0aCaZE4NBeF+Jw/v+TmHFhn/w8hlQndFLNzjHdQ3az58eXXB7joXjpSGdCaz+0smnK43c/mZgF1LIR1RN1uaz1ux+3cwOGgq4DsAbFHHOuGSKXnNCpdLUgelWLtr8E92MJIQ3JhKxAZ+9uYVf3oeT1s2AsNRrLzz//kOq8+kaJpSv1RmkKfaiP4gAAA==";
const STYLE = `
:root{color-scheme:dark;--bg:#07090d;--card:#14161c;--line:#262a33;--ink:#f4f5f7;--dim:#a2a7b2;--blue:#338ced;--fresh:#e76624;--press:#2a6bff}
@media (prefers-color-scheme:light){:root{color-scheme:light;--bg:#f2f3f6;--card:#fff;--line:#e0e3e9;--ink:#14161c;--dim:#5b606c;--blue:#257de0;--fresh:#f47230;--press:#1f5eff}}
*{box-sizing:border-box;margin:0}
body{background:var(--bg);color:var(--ink);font:400 16px/1.45 system-ui,Roboto,sans-serif;-webkit-text-size-adjust:100%}
main{max-width:720px;margin:0 auto;padding:max(20px,env(safe-area-inset-top)) 16px 48px}
header{display:flex;align-items:center;gap:12px;margin:4px 0 26px}
.logo{width:44px;height:44px;flex:none}
h1{font-size:19px;line-height:1.2;font-weight:700}
h2{font-size:17px;font-weight:650;margin-bottom:2px}
small,.dim{color:var(--dim);font-size:14px}
.card{background:var(--card);border:1px solid var(--line);border-radius:22px;padding:20px;margin-bottom:14px}
.hero b{display:block;font-size:64px;line-height:1;font-weight:700;letter-spacing:-.02em;margin:6px 0 8px}
.big{font-size:32px;line-height:1.15;margin:6px 0 4px}.hero p{margin-top:12px}a.btn{text-decoration:none;margin-bottom:14px}
ol{padding-left:22px;margin:8px 0 10px}li{margin:4px 0}
.two{display:grid;grid-template-columns:1fr 1fr;gap:14px}
.two b{display:block;font-size:32px;line-height:1.1;font-weight:650;margin:4px 0}
.key{display:flex;gap:16px;margin:10px 0 0}
.key span::before{content:"";display:inline-block;width:10px;height:10px;border-radius:3px;margin-right:6px;background:var(--c)}
.plot{position:relative;height:172px;margin:22px 0 6px 34px;border-bottom:1px solid var(--line)}
.plot i{position:absolute;left:0;right:0;border-top:1px solid var(--line)}
.plot i::before{content:attr(data-n);position:absolute;right:100%;margin-right:8px;top:-.7em;font:400 12px/1.4 system-ui,Roboto,sans-serif;color:var(--dim);font-variant-numeric:tabular-nums}
.bars{position:absolute;inset:0;display:flex}
.bars button{all:unset;flex:1;min-width:0;position:relative;height:100%;cursor:pointer}
.bars .col{position:absolute;bottom:0;left:50%;width:min(24px,calc(100% - 2px));transform:translateX(-50%);border-radius:4px 4px 0 0;background:var(--blue);display:flex;align-items:flex-end;overflow:hidden}
.bars em{display:block;width:100%;background:var(--fresh);border-top:2px solid var(--card)}
.bars button:hover,.bars button:focus-visible{background:color-mix(in srgb,var(--ink) 7%,transparent)}
.tip{display:none;position:absolute;bottom:calc(100% + 6px);left:50%;transform:translateX(-50%);background:var(--ink);color:var(--bg);border-radius:10px;padding:7px 10px;font-size:13px;line-height:1.35;white-space:nowrap;z-index:2;pointer-events:none}
.tip b{font-size:15px}
.bars button:hover .tip,.bars button:focus .tip{display:block}
.bars button:nth-child(-n+8) .tip{left:0;transform:none}
.bars button:nth-child(n+23) .tip{left:auto;right:0;transform:none}
.ends{display:flex;justify-content:space-between;margin-left:34px;font-size:12px;color:var(--dim)}
details{margin-top:16px}summary{cursor:pointer;padding:10px 0;font-weight:600}
table{width:100%;border-collapse:collapse;font-variant-numeric:tabular-nums}
th,td{padding:9px 0;border-top:1px solid var(--line);text-align:right;font-weight:400}
th{color:var(--dim);font-size:14px;border:0}th:first-child,td:first-child{text-align:left}
form{display:contents}[hidden]{display:none!important}
.btn{all:unset;box-sizing:border-box;display:block;width:100%;text-align:center;padding:14px;border-radius:16px;font-weight:650;cursor:pointer;background:var(--card);border:1px solid var(--line);margin-bottom:10px}
.btn.main{background:var(--press);border-color:transparent;color:#fff}
.btn:focus-visible,summary:focus-visible{outline:2px solid var(--blue);outline-offset:2px}
hr{border:0;border-top:1px solid var(--line);margin:18px 0}.card p{margin-top:8px}.card .btn{margin:12px 0 0}.wait .btn{margin-top:10px}
input:not([type]){width:100%;margin-top:6px;padding:13px;border-radius:14px;border:1px solid var(--line);background:var(--bg);color:inherit;font:inherit}
.far{height:6px;border-radius:3px;background:var(--line);margin-top:12px;overflow:hidden}.far i{display:block;height:100%;width:0;background:var(--press)}
.link{user-select:all;word-break:break-all;font:14px/1.5 ui-monospace,monospace;background:var(--bg);border-radius:12px;padding:12px;margin-top:12px}
p+p{margin-top:8px}
.news{display:flex;gap:14px;align-items:center}.news img{width:112px;aspect-ratio:16/9;object-fit:cover;border-radius:10px;flex:none}.news p{margin:0;overflow-wrap:anywhere}
input::placeholder{color:var(--dim)}`;

/** Every page of this site. `script` runs only with its own one-time number. */
function page({ title, body, script = "" }, status = 200) {
	const nonce = secret();
	return new Response(
		`<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><meta name="robots" content="noindex"><title>${title}</title><link rel="icon" href="${LOGO}"><style>${STYLE}</style><main><header><img class="logo" src="${LOGO}" alt=""><div><h1>RushStudio</h1><small>${title}</small></div></header>${body}</main>${script && `<script nonce="${nonce}">${script}</script>`}</html>`,
		{
			status,
			headers: {
				"Content-Type": "text/html; charset=utf-8",
				"Cache-Control": "no-store",
				"X-Content-Type-Options": "nosniff",
				"X-Robots-Tag": "noindex",
				"Referrer-Policy": "same-origin",
				"Content-Security-Policy": `default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-${nonce}'; img-src data: 'self'; connect-src 'self'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'`,
			},
		},
	);
}

/**
 * What everyone else sees. A one-time link carries its number after the '#',
 * which browsers never send by themselves, so a preview of the link can't use
 * it up. The button does.
 */
const shut = (why = "") => ({
	title: "Private page",
	body: `<div class="card"><h2 id="t">${why || "This page is private"}</h2><p class="dim" id="d">${why ? "Ask for a new link." : "It opens with a link made for its owner."}</p></div><form method="post" action="/open" id="f" hidden><input type="hidden" name="key" id="k"><button class="btn main">Open my numbers</button></form>`,
	script: `const w=location.hash.slice(1);if(/^[0-9a-f]{48}$/.test(w)){history.replaceState(null,"",location.pathname);k.value=w;f.hidden=false;t.textContent="Your numbers are ready";d.textContent="This link works once, and this browser stays signed in after it."}`,
});

const nice = (n) => n.toLocaleString("en-IN");
const short = (day) => new Date(day + "T00:00:00Z").toLocaleDateString("en-GB", { day: "numeric", month: "short", timeZone: "UTC" });

/** A round top for the chart: 1, 2 or 5 and noughts, in at most four steps. */
function steps(most) {
	const raw = Math.max(1, most) / 4;
	const ten = 10 ** Math.floor(Math.log10(raw));
	const step = Math.max(1, [1, 2, 5, 10].map((m) => m * ten).find((s) => s >= raw));
	const top = Math.ceil(Math.max(1, most) / step) * step;
	return { top, at: Array.from({ length: Math.round(top / step) }, (_, i) => (i + 1) * step) };
}

/** The owner's card for the app file: what is out, what waits, and a place for the next one. */
function app(out, draft) {
	const size = (r) => `${(r.bytes / 1e6).toFixed(1)} MB`;
	const own = out?.part > 0;
	const must = own && out.oldest > 0;
	const now = !out
		? `<p class="dim">No version is out yet.</p>`
		: `<p><b>Version ${safe(out.version)} (build ${Number(out.build)})</b> is out${own ? `, ${size(out)}. It downloads from here.` : ". Its download is on another site."}</p>`;
	const rule = !own
		? ""
		: must
			? `<p>Older versions have to update before they can go on.</p><form method="post"><input type="hidden" name="build" value="${Number(out.build)}"><button class="btn" name="do" value="may">Let older versions work again</button></form>`
			: `<p class="dim">Updating is their choice.</p><details><summary>Make everyone update</summary><p class="dim">Phones with an older version show only the update when they open the app, within a day. Their games stay, and they can save copies. A phone without internet, or one where the update fails, can go on. The first version that knows this is build 25.</p><form method="post"><input type="hidden" name="build" value="${Number(out.build)}"><button class="btn" name="do" value="must">Older versions must update</button></form></details><details><summary>Take build ${Number(out.build)} back</summary><p class="dim">Phones see the version before it again. Whoever has it already keeps it.</p><form method="post"><input type="hidden" name="build" value="${Number(out.build)}"><button class="btn" name="do" value="back">Take it back</button></form></details>`;
	const next = draft
		? `<div class="wait"><p><b>Version ${safe(draft.version)} (build ${Number(draft.build)})</b>, ${size(draft)}, is here. Nobody else can see it yet.</p><form method="post"><label class="dim" for="notes">What's new, in a few words</label><input id="notes" name="notes" maxlength="150" autocomplete="off"><button class="btn main" name="do" value="show">Show it to everyone</button><button class="btn" name="do" value="drop">Delete it</button></form></div>`
		: `<label class="btn" id="pick">Upload a new app file<input type="file" id="file" accept=".apk,application/vnd.android.package-archive" hidden></label><p class="dim" id="said">Choose the .apk. Nobody sees it until you say so.</p><div class="far" id="far" hidden><i></i></div>`;
	return `<div class="card" id="app"><h2>The app file</h2>${now}${rule}<hr>${next}</div>`;
}

/** The owner's card for the news on Home. */
function writing(list, said) {
	const why = { link: "That link doesn't look right. It has to start with https://", title: "Give it a title. Only a YouTube video brings its own.", out: "It's out.", gone: "It's gone." }[said];
	const one = (n) => `<hr><div class="news">${n.picture ? `<img src="/news/pic/${Number(n.id)}" alt="" loading="lazy">` : ""}<div><p><b>${safe(n.title)}</b></p><small>${short(n.day)}${n.link ? `, ${safe(new URL(n.link).hostname.replace(/^www\./, ""))}` : ""}</small></div></div><details><summary>Take it down</summary><form method="post"><input type="hidden" name="id" value="${Number(n.id)}"><button class="btn" name="do" value="unpost">Yes, take it down</button></form></details>`;
	return `<div class="card" id="news"><h2>News on Home</h2><p class="dim">Everyone whose app has news sees the newest one on Home within about three hours. People who switched notifications on also get one on their phone, by day. New videos on your channel are told to them by themselves, so you don't have to post those here for that.</p>${why ? `<p><b>${why}</b></p>` : ""}
<form method="post"><p><label class="dim" for="nl">Link, if there is one. For a YouTube video that's all you need.</label><input id="nl" name="link" maxlength="400" inputmode="url" autocomplete="off" placeholder="https://"></p><p><label class="dim" for="nt">Title</label><input id="nt" name="title" maxlength="80" autocomplete="off"></p><p><label class="dim" for="nx">A few words more, if you like</label><input id="nx" name="text" maxlength="240" autocomplete="off"></p><button class="btn main" name="do" value="post">Post it for everyone</button></form>${list.map(one).join("")}</div>`;
}

/** Runs in the owner's browser: is it the real app, which build, and up it goes. */
const UPLOAD = `
const said=document.getElementById("said"),far=document.getElementById("far"),file=document.getElementById("file");
const hex=(b)=>[...new Uint8Array(b)].map((x)=>x.toString(16).padStart(2,"0")).join("");
const sha=async(b)=>hex(await crypto.subtle.digest("SHA-256",b));
async function look(all){
 const v=new DataView(all),u4=(o)=>v.getUint32(o,true),u8=(o)=>Number(v.getBigUint64(o,true)),u2=(o)=>v.getUint16(o,true);
 const text=(o,n)=>new TextDecoder().decode(new Uint8Array(all,o,n));
 let e=all.byteLength-22;while(e>0&&u4(e)!==0x06054b50)e--;
 if(e<=0)throw "This isn't an app file.";
 const dir=u4(e+16);
 if(text(dir-16,16)!=="APK Sig Block 42")throw "This app file isn't signed.";
 let o=dir-u8(dir-24)-8+8,cert="";
 while(o<dir-24){const n=u8(o),id=u4(o+8);if(id===0xf05368c0){
  const data=o+12+4+4+4,digests=u4(data),certs=data+4+digests;cert=await sha(all.slice(certs+8,certs+8+u4(certs+4)));}o+=8+n}
 if(cert!=="${SIGNED_BY}")throw "This file isn't signed with RushStudio's own key, so no phone would take it.";
 let man=null;
 for(let c=dir,i=0;i<u2(e+10);i++){const n=u2(c+28);if(text(c+46,n)==="AndroidManifest.xml"){
   const at=u4(c+42),from=at+30+u2(at+26)+u2(at+28),raw=all.slice(from,from+u4(c+20));
   man=u2(c+10)?await new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream("deflate-raw"))).arrayBuffer():raw;break}
  c+=46+n+u2(c+30)+u2(c+32)}
 if(!man)throw "This isn't an app file.";
 const m=new DataView(man),count=m.getUint32(16,true),wide=!(m.getUint32(24,true)&256),base=8+m.getUint32(28,true);
 const word=(i)=>{if(i===0xffffffff||i>=count)return"";let p=base+m.getUint32(36+4*i,true);
  if(wide){const n=m.getUint16(p,true);return new TextDecoder("utf-16le").decode(new Uint8Array(man,p+2,n*2))}
  p+=m.getUint8(p)&128?2:1;let n=m.getUint8(p++);if(n&128)n=(n&127)<<8|m.getUint8(p++);return new TextDecoder().decode(new Uint8Array(man,p,n))};
 let p=8;while(p<man.byteLength&&m.getUint16(p,true)!==0x0102)p+=m.getUint32(p+4,true);
 const out={},n=m.getUint16(p+28,true);
 for(let i=0,a=p+16+m.getUint16(p+24,true);i<n;i++,a+=20)out[word(m.getUint32(a+4,true))]=m.getUint8(a+15)===3?word(m.getUint32(a+16,true)):m.getUint32(a+16,true);
 if(out.package!=="${APP}")throw "That's another app, not RushStudio.";
 return{build:out.versionCode%1000,version:out.versionName}}
const ask=async(what,q,body)=>{for(let i=0;;i++){let r;try{r=await fetch("/upload/"+what+"?"+new URLSearchParams(q),{method:"POST",body})}catch{}
 if(r?.ok)return r.json();if(r&&r.status<500&&r.status!==429||i===4)throw (await r?.json().catch(()=>0))?.error||"The upload stopped. Check your internet and choose the file again.";await new Promise((d)=>setTimeout(d,1500*(i+1)))}};
if(file)file.onchange=async()=>{const f=file.files[0];if(!f)return;file.disabled=true;
 try{said.textContent="Looking at the file...";const all=await f.arrayBuffer(),is=await look(all),sha256=await sha(all);
  const{part}=await ask("new",{sha256,build:is.build,version:is.version,bytes:all.byteLength});far.hidden=false;
  const parts=Math.ceil(all.byteLength/part);
  for(let n=0;n<parts;n++){said.textContent="Uploading version "+is.version+" (build "+is.build+"): "+Math.round(n*part/1e6)+" of "+Math.round(all.byteLength/1e6)+" MB. Keep this page open.";
   await ask("part",{sha256,n},all.slice(n*part,(n+1)*part));far.firstChild.style.width=(n+1)/parts*100+"%"}
  said.textContent="Checking it...";const back=new Uint8Array(all.byteLength);
  for(let n=0;n<parts;n++){let b;for(let i=0;i<5&&!b;i++){const r=await fetch("/part/"+sha256+"/"+n,{cache:"no-store"});if(r.ok)b=await r.arrayBuffer();else await new Promise((d)=>setTimeout(d,3000))}
   if(!b)throw "The file didn't arrive whole. Choose it again.";back.set(new Uint8Array(b),n*part)}
  if(await sha(back)!==sha256)throw "The file didn't arrive whole. Choose it again.";
  await ask("whole",{sha256});location.replace("/numbers");
 }catch(x){said.textContent=typeof x==="string"?x:"This isn't an app file.";far.hidden=true;file.disabled=false;file.value=""}};`;

function sheet(days, all, reports, at, link, file) {
	const today = days[days.length - 1];
	const { top, at: lines } = steps(Math.max(...days.map((d) => d.people)));
	const bar = (d) => {
		const high = (d.people / top) * 100;
		const said = `${short(d.day)}: ${nice(d.people)} used it, ${nice(d.fresh)} new`;
		return `<button aria-label="${said}"><span class="col" style="height:${high.toFixed(2)}%">${d.fresh && d.people ? `<em style="height:${((d.fresh / d.people) * 100).toFixed(2)}%"></em>` : ""}</span><span class="tip"><b>${nice(d.people)}</b> used it<br><b>${nice(d.fresh)}</b> new<br>${short(d.day)}</span></button>`;
	};
	return {
		title: "How many people use it",
		body: `<div class="card hero"><small>All users</small><b>${nice(all.total)}</b><small>${all.since ? `Counted since ${short(all.since)}` : "Nobody counted yet. It starts with the first phone that has the new version."}</small></div>
<div class="two"><div class="card"><small>Used it today</small><b>${nice(today.people)}</b><small>So far, at ${at}</small></div><div class="card"><small>New today</small><b>${nice(today.fresh)}</b><small>First time counted</small></div></div>
<div class="card"><h2>Each day</h2><small>The last 30 days. Tap a bar for its numbers.</small><div class="key"><span class="dim" style="--c:var(--blue)">Came back</span><span class="dim" style="--c:var(--fresh)">New</span></div>
<div class="plot">${lines.map((n) => `<i style="bottom:${((n / top) * 100).toFixed(2)}%" data-n="${n >= 10000 ? n / 1000 + "K" : nice(n)}"></i>`).join("")}<div class="bars">${days.map(bar).join("")}</div></div><div class="ends"><span>${short(days[0].day)}</span><span>Today</span></div>
<details><summary>Show as a table</summary><table><tr><th>Day</th><th>Used it</th><th>New</th></tr>${[...days].reverse().map((d) => `<tr><td>${short(d.day)}</td><td>${nice(d.people)}</td><td>${nice(d.fresh)}</td></tr>`).join("")}</table></details></div>
${file}
<div class="card"><h2>Problem reports: ${nice(reports)}</h2><p class="dim">Read them in Cloudflare, under Storage &amp; databases, D1, rushstudio-app, reports.</p></div>
<div class="card"><h2>What is counted</h2><p class="dim">Phones with the version that counts, once a day each, on Indian time. A phone that is offline or switched the count off isn't in here, and someone who installs the app again counts as new again.</p><p class="dim">The app has a public address for this, so anyone who tries can add made-up counts. There's a limit, but take the numbers as close, not exact.</p></div>
${link ? `<div class="card"><h2>Your link for another device</h2><p class="dim">It works once, for one day. Whoever opens it sees this page, so only send it to yourself.</p><div class="link">${link}</div></div>` : ""}
<form method="post"><button class="btn" name="do" value="link">Open this on another device</button><button class="btn" name="do" value="leave">Sign out on this device</button></form>`,
		script: UPLOAD,
	};
}

const site = {
	async fetch(request, env, ctx) {
		const { pathname, origin } = new URL(request.url);
		const is = (path, method) => pathname === path && request.method === method;
		try {
			if (is("/version", "GET")) return await version(env, origin);
			if (is("/problem", "POST")) return await problem(request, env);
			if (is("/count", "POST")) return await count(request, env);
			if (is("/get", "GET")) return await get(env);
			if (is("/news", "GET")) return await news(env, origin);
			if (is("/ping", "GET")) return await ping(env);
			if (is("/share", "POST")) return await shareGame(request, env);
			const g = /^\/(?:share|g)\/([a-z0-9]{10})(\/file|\/stop|\/report)?$/.exec(pathname);
			if (g) {
				const [page, what] = [pathname.startsWith("/g/"), g[2]];
				if (request.method === "GET" && !what) return await (page ? gamePage : aboutGame)(env, g[1]);
				if (request.method === "GET" && what === "/file" && !page) return await gameFile(env, g[1]);
				if (request.method === "POST" && what === "/stop" && !page) return await stopGame(request, env, g[1]);
				if (request.method === "POST" && what === "/report" && !page) return await reportGame(request, env, g[1]);
			}
			if (is("/.well-known/assetlinks.json", "GET")) return assetLinks();
			const pic = /^\/news\/pic\/(\d{1,9})$/.exec(pathname);
			if (pic && request.method === "GET") return await newsPicture(env, pic[1]);
			const piece = /^\/part\/([0-9a-f]{64})\/(\d{1,3})$/.exec(pathname);
			if (piece && request.method === "GET") return await part(request, env, piece[1], Number(piece[2]));
			if (is("/" + FILE, "GET") || is("/" + FILE, "HEAD")) return await whole(request, env, ctx);
			const up = /^\/upload\/(new|part|whole)$/.exec(pathname);
			if (up && request.method === "POST") return fromHere(request, origin) && (await mayRead(request, env)) ? await upload(request, env, up[1]) : answer(403, { error: "This page isn't open any more. Reload it." });
			if (is("/numbers", "GET")) return await numbers(request, env, origin, false);
			if (is("/numbers", "POST")) return await numbers(request, env, origin, true);
			if (is("/open", "POST")) return await open(request, env, origin);
		} catch {
			return answer(503, { error: "not now" });
		}
		return answer(404, { error: "nothing here" });
	},
};

export default site;
