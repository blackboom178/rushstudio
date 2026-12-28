// node --test tools/rush/service/games.test.mjs   (Node 22.5 or newer)
import assert from "node:assert";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import worker from "./worker.js";

const GAME = Buffer.concat([Buffer.from("<roblox!\x89\xff\r\n\x1a\n", "latin1"), Buffer.alloc(200)]);

function world() {
	const db = new DatabaseSync(":memory:");
	db.exec(readFileSync(new URL("schema.sql", import.meta.url), "utf8"));
	const DB = {
		prepare: (sql) => {
			const s = db.prepare(sql);
			const go = (...a) => ({
				run: async () => (/^\s*(SELECT|WITH)/.test(sql) ? { results: s.all(...a), meta: { changes: 0 } } : { results: [], meta: { changes: Number(s.run(...a).changes) } }),
				all: async () => ({ results: s.all(...a) }),
				first: async () => s.get(...a) ?? null,
			});
			return { ...go(), bind: go };
		},
		batch: async (all) => {
			const out = [];
			for (const one of all) out.push(await one.run());
			return out;
		},
	};
	const files = new Map();
	const FILES = { get: async (k) => files.get(k) ?? null, put: async (k, v, o) => void files.set(k, v, assert.ok(o.expirationTtl > 86400)), delete: async (k) => void files.delete(k) };
	const send = (path, init, ip = "1.1.1.1") => {
		const r = new Request(`https://x.test${path}`, { ...init, headers: {} });
		const head = { "cf-connecting-ip": ip, "content-length": init?.body?.length, ...init?.headers };
		return worker.fetch({ url: r.url, method: r.method, body: r.body, arrayBuffer: () => r.arrayBuffer(), headers: { get: (k) => head[k.toLowerCase()] ?? null } }, { DB, FILES });
	};
	const share = (name = "My game", ip, body = GAME) => send(`/share?name=${encodeURIComponent(name)}`, { method: "POST", body }, ip);
	const post = (path, body, ip) => send(path, { method: "POST", body: JSON.stringify(body) }, ip);
	return { db, files, send, share, post };
}

test("a shared game can be opened by its link and nothing says who shared it", async () => {
	const { db, send, share } = world();
	const r = await (await share("Tower <b>Defense</b>\n")).json();
	assert.match(r.code, /^[a-z2-9]{10}$/);
	assert.match(r.key, /^[0-9a-f]{48}$/);
	const about = await (await send(`/share/${r.code}`)).json();
	assert.equal(about.name, "Tower  b Defense /b");
	assert.equal(about.bytes, GAME.length);
	assert.deepEqual(Buffer.from(await (await send(`/share/${r.code}/file`)).arrayBuffer()), GAME);
	assert.equal(db.prepare("SELECT opens FROM games").get().opens, 1);
	// The key itself is not kept, and no address either.
	assert.ok(!JSON.stringify(db.prepare("SELECT * FROM games").all()).includes(r.key));
	const html = await (await send(`/g/${r.code}`)).text();
	assert.ok(html.includes(`intent://g/${r.code}#Intent;scheme=rushstudio;package=com.rushverse.rushstudio;`));
	assert.equal((await send("/g/aaaaaaaaaa")).status, 404);
	assert.equal((await send("/share/aaaaaaaaaa/file")).status, 404);
});

test("names are only words on the page", async () => {
	const { db, send, share } = world();
	const r = await (await share("x")).json();
	db.exec(`UPDATE games SET name = '"><script>alert(1)</script>'`);
	const html = await (await send(`/g/${r.code}`)).text();
	assert.ok(!html.includes("<script>alert"));
});

test("what isn't a game, has no name or is too big is refused", async () => {
	const { share, files } = world();
	assert.equal((await share("a", undefined, Buffer.from("<html>".repeat(30)))).status, 400);
	assert.equal((await share(" ")).status, 400);
	assert.equal((await share("a", undefined, Buffer.concat([GAME, Buffer.alloc(4 * 1024 * 1024)]))).status, 413);
	assert.equal(files.size, 0);
});

test("one sender can't flood it, and it says when it's full", async () => {
	const { db, share } = world();
	for (let i = 0; i < 6; i++) assert.equal((await share()).status, 200);
	assert.equal((await share()).status, 429);
	assert.equal((await share("a", "2.2.2.2")).status, 200);
	db.exec("UPDATE games SET bytes = 700000000");
	assert.equal((await share("a", "3.3.3.3")).status, 507);
});

test("only its owner takes a game back, and old ones go by themselves", async () => {
	const { db, files, send, share, post } = world();
	const [a, b] = [await (await share("a")).json(), await (await share("b")).json()];
	assert.equal((await post(`/share/${a.code}/stop`, { key: b.key })).status, 404);
	assert.equal((await post(`/share/${a.code}/stop`, { key: "x" })).status, 400);
	assert.equal((await send(`/share/${a.code}`)).status, 200);
	assert.equal((await post(`/share/${a.code}/stop`, { key: a.key })).status, 204);
	assert.equal((await send(`/share/${a.code}`)).status, 404);
	assert.equal(files.size, 1);
	db.exec("UPDATE games SET until = unixepoch() - 1");
	assert.equal((await send(`/share/${b.code}/file`)).status, 404);
	await share("c");
	assert.equal(db.prepare("SELECT count(*) n FROM games").get().n, 1);
});

test("three different people hide a game, and the owner of the site decides", async () => {
	const { db, send, share, post } = world();
	const g = await (await share()).json();
	for (let i = 0; i < 4; i++) assert.equal((await post(`/share/${g.code}/report`, {})).status, 204);
	await post(`/share/${g.code}/report`, {}, "2.2.2.2");
	assert.equal((await send(`/share/${g.code}`)).status, 200);
	await post(`/share/${g.code}/report`, {}, "3.3.3.3");
	for (const p of [`/share/${g.code}`, `/share/${g.code}/file`, `/g/${g.code}`]) assert.equal((await send(p)).status, 404, p);
	assert.ok(!JSON.stringify(db.prepare("SELECT * FROM game_reports").all()).includes("1.1.1.1"));
	// Nobody else may decide.
	const press = (body, cookie, origin = "https://x.test") => send("/numbers", { method: "POST", body, headers: { origin, cookie } });
	await press(`do=fine&code=${g.code}`, "");
	assert.equal((await send(`/share/${g.code}`)).status, 404);
	const { createHash } = await import("node:crypto");
	const key = "ab".repeat(24);
	db.prepare("INSERT INTO doors VALUES (?, 'browser', unixepoch() + 999)").run(createHash("sha256").update(key).digest("hex"));
	const cookie = "__Host-rush=" + key;
	const html = await (await send("/numbers", { headers: { cookie } })).text();
	assert.ok(html.includes("Shared games: 1") && html.includes("3 reports") && html.includes(g.code));
	// To decide, the owner has to see it: it's back for an hour.
	await press(`do=look&code=${g.code}`, cookie);
	assert.equal((await send(`/share/${g.code}/file`)).status, 200);
	db.exec("UPDATE games SET hidden = unixepoch() - 1");
	assert.equal((await send(`/share/${g.code}/file`)).status, 404);
	await press(`do=fine&code=${g.code}`, cookie, "https://evil.test");
	assert.equal((await send(`/share/${g.code}`)).status, 404);
	await press(`do=fine&code=${g.code}`, cookie);
	assert.equal((await send(`/share/${g.code}`)).status, 200);
	await post(`/share/${g.code}/report`, {}, "4.4.4.4");
	assert.equal((await send(`/share/${g.code}`)).status, 200, "it stays once it was looked at");
	await press(`do=dropgame&code=${g.code}`, cookie);
	assert.equal((await send(`/share/${g.code}`)).status, 404);
});

test("a phone hears of the newest version, news and video, once each", async () => {
	const { db, send } = world();
	const real = globalThis.fetch;
	const feed = (id) => async (u) => (assert.ok(String(u).startsWith("https://www.youtube.com/feeds/")), new Response(`<feed><title>x</title><entry><yt:videoId>${id}</yt:videoId><title>Fast &amp; new</title><published>2026-12-20T10:00:00+00:00</published></entry></feed>`));
	try {
		globalThis.fetch = feed("abcdefghijk");
		db.exec("INSERT INTO release (build, version, notes, part) VALUES (28, '0.11.2', 'More', 4194304); INSERT INTO news (title, text, link, at) VALUES ('Hi', 'there', '', 5)");
		assert.deepEqual(await (await send("/ping")).json(), { build: 28, version: "0.11.2", notes: "More", news: { id: 1, title: "Hi", text: "there" }, video: { id: "abcdefghijk", at: 1766224800 + 365 * 86400, title: "Fast & new" } });
		db.exec("UPDATE news SET link = 'https://youtu.be/abcdefghijk'");
		assert.equal((await (await send("/ping")).json()).news, undefined, "not twice");
		globalThis.fetch = async () => { throw new Error("offline"); };
		const a = await (await send("/ping")).json();
		assert.equal(a.video, undefined);
		assert.equal(a.build, 28);
	} finally {
		globalThis.fetch = real;
	}
});

test("Android may open these links in the app that has our signature", async () => {
	const [a] = await (await world().send("/.well-known/assetlinks.json")).json();
	assert.equal(a.target.package_name, "com.rushverse.rushstudio");
	assert.match(a.target.sha256_cert_fingerprints[0], /^([0-9A-F]{2}:){31}[0-9A-F]{2}$/);
});
