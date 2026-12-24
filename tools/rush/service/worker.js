// The small service behind RushStudio: "is there a newer version?", "report a
// problem", "one more person used it today", and a private page with those
// numbers. It runs as a Cloudflare Pages project with one D1 database
// (schema.sql). README.md says how to use it.
//
// It keeps the text of a report and its time, and two counters a day. No
// address, no account, no cookie, nothing about who sent it. Only the private
// page has a cookie: the key of its owner's own browser.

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
	const r = await env.DB.prepare("SELECT version, build, notes, page, link FROM release ORDER BY build DESC LIMIT 1").first();
	if (!r) return answer(404, { error: "none yet" });
	return answer(200, { version: r.version, build: r.build, notes: r.notes || "", page: r.page || (web(r.link) ? origin + "/get" : null) });
}
const web = (u) => typeof u === "string" && /^https:\/\/[^\s"'<>\\]+$/.test(u);

/** The page behind "Get it". Its link can be changed in the database at any time. */
async function get(env) {
	const r = await env.DB.prepare("SELECT version, build, notes, link, bytes, sha256 FROM release ORDER BY build DESC LIMIT 1").first();
	if (!r || !web(r.link)) return page({ title: "Download", body: `<div class="card"><h2>The new version isn't out yet</h2><p class="dim">Come back a little later.</p></div>` }, 404);
	const site = new URL(r.link).hostname.replace(/^www\./, "");
	const size = r.bytes > 0 ? `${(r.bytes / 1e6).toFixed(1)} MB` : "";
	const mark = /^[0-9a-f]{64}$/.test(r.sha256 || "") ? r.sha256 : "";
	return page({
		title: "Download",
		body: `<div class="card hero"><small>For Android 9 or newer</small><h2 class="big">Version ${safe(r.version)}</h2><small>Build ${Number(r.build)}${size && `, ${size}`}</small>${r.notes ? `<p>${safe(r.notes)}</p>` : ""}</div>
<a class="btn main" rel="noreferrer" href="${safe(r.link)}">Get it from ${safe(site)}</a>
<div class="card"><h2>Installing it</h2><ol><li>Download the file${size && `. It's ${size}`}.</li><li>Open it. Android may ask you to allow installing from your browser.</li><li>Tap Update. Your games stay where they are.</li></ol><p class="dim">Don't uninstall the app you have, because that deletes the games on your phone.</p></div>
${mark && `<div class="card"><h2>Is it the real file?</h2><p class="dim">Android only updates RushStudio with a file that has our signature. If it refuses, don't install that file.</p><p class="dim">To check the download itself, compare its SHA-256 with this:</p><div class="link">${mark}</div></div>`}`,
	});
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
	const [days, all, reports, now] = await env.DB.batch([
		env.DB.prepare(`WITH RECURSIVE d(n) AS (SELECT 0 UNION ALL SELECT n + 1 FROM d WHERE n < 29)
			SELECT date('now', '+330 minutes', '-' || n || ' days') AS day,
			coalesce((SELECT people FROM days WHERE day = date('now', '+330 minutes', '-' || n || ' days')), 0) AS people,
			coalesce((SELECT fresh FROM days WHERE day = date('now', '+330 minutes', '-' || n || ' days')), 0) AS fresh FROM d ORDER BY n DESC`),
		env.DB.prepare("SELECT coalesce(sum(fresh), 0) AS total, min(day) AS since FROM days"),
		env.DB.prepare("SELECT count(*) AS n FROM reports"),
		env.DB.prepare("SELECT strftime('%H:%M', 'now', '+330 minutes') AS at"),
	]);
	return page(sheet(days.results, all.results[0], reports.results[0].n, now.results[0].at, link));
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
.link{user-select:all;word-break:break-all;font:14px/1.5 ui-monospace,monospace;background:var(--bg);border-radius:12px;padding:12px;margin-top:12px}
p+p{margin-top:8px}`;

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
				"Content-Security-Policy": `default-src 'none'; style-src 'unsafe-inline'; script-src 'nonce-${nonce}'; img-src data:; form-action 'self'; frame-ancestors 'none'; base-uri 'none'`,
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

function sheet(days, all, reports, at, link) {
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
<div class="card"><h2>Problem reports: ${nice(reports)}</h2><p class="dim">Read them in Cloudflare, under Storage &amp; databases, D1, rushstudio-app, reports.</p></div>
<div class="card"><h2>What is counted</h2><p class="dim">Phones with the version that counts, once a day each, on Indian time. A phone that is offline or switched the count off isn't in here, and someone who installs the app again counts as new again.</p><p class="dim">The app has a public address for this, so anyone who tries can add made-up counts. There's a limit, but take the numbers as close, not exact.</p></div>
${link ? `<div class="card"><h2>Your link for another device</h2><p class="dim">It works once, for one day. Whoever opens it sees this page, so only send it to yourself.</p><div class="link">${link}</div></div>` : ""}
<form method="post"><button class="btn" name="do" value="link">Open this on another device</button><button class="btn" name="do" value="leave">Sign out on this device</button></form>`,
	};
}

const site = {
	async fetch(request, env) {
		const { pathname, origin } = new URL(request.url);
		const is = (path, method) => pathname === path && request.method === method;
		try {
			if (is("/version", "GET")) return await version(env, origin);
			if (is("/problem", "POST")) return await problem(request, env);
			if (is("/count", "POST")) return await count(request, env);
			if (is("/get", "GET")) return await get(env);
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
