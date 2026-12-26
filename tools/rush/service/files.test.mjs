// node --test tools/rush/service/files.test.mjs
// The app file: uploaded from the private page, shown, fetched by phones and
// browsers, and required. Runs the service in Cloudflare's own runtime on this
// computer. Needs wrangler (its miniflare): NODE_MODULES says which
// node_modules folder holds it. APK=<a real RushStudio .apk> also tries the
// page's own reading of the file.
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const need = createRequire(path.join(process.env.NODE_MODULES || process.cwd(), "x.js"));
const { Miniflare, Log, LogLevel, convertV4MiniflareOptions } = await import(pathToFileURL(need.resolve("miniflare"))).then((m) => m.default ?? m);
const here = path.dirname(fileURLToPath(import.meta.url));
const sha = (b) => createHash("sha256").update(b).digest("hex");

// What YouTube would say. Nothing in here goes to the internet.
const PIC = Buffer.concat([Buffer.from([0xff, 0xd8, 0xff, 0xe0]), randomBytes(5000)]);
const asked = [];
const youtube = async (r) => {
	const u = new URL(r.url);
	asked.push(u.hostname);
	if (u.hostname === "www.youtube.com") return Response.json({ title: "I built a game <in one day>" });
	return u.pathname.endsWith("/mqdefault.jpg") ? new Response(PIC) : new Response("no", { status: 404 });
};

let mf, base, db, cookie;
before(async () => {
	mf = new Miniflare(convertV4MiniflareOptions({ log: new Log(LogLevel.ERROR), modules: true, compatibilityDate: "2026-12-01", script: readFileSync(path.join(here, "worker.js"), "utf8"), d1Databases: ["DB"], kvNamespaces: ["FILES"], outboundService: youtube, port: 0 }));
	base = (await mf.ready).origin;
	db = await mf.getD1Database("DB");
	for (const line of readFileSync(path.join(here, "schema.sql"), "utf8").replace(/--.*$/gm, "").split(";")) if (line.trim()) await db.prepare(line).run();
	const key = "ab".repeat(24);
	await db.prepare("INSERT INTO doors VALUES (?1, 'browser', unixepoch() + 600)").bind(sha(key)).run();
	cookie = "__Host-rush=" + key;
});
after(() => mf.dispose());

const go = (p, init = {}) => fetch(base + p, { redirect: "manual", ...init });
const mine = (p, body, more = {}) => go(p, { method: "POST", body, headers: { cookie, origin: base, ...more } });
const press = (o) => mine("/numbers", new URLSearchParams(o).toString());
const said = async () => (await go("/version")).json();
const app = (size) => { const b = randomBytes(size); return { b, sha256: sha(b) }; };
const q = (o) => new URLSearchParams(o).toString();

async function put(a, build, { skip = -1 } = {}) {
	const r = await mine("/upload/new?" + q({ sha256: a.sha256, build, version: "0.11.2", bytes: a.b.length }));
	if (r.status !== 200) return r;
	const { part } = await r.json();
	for (let n = 0; n * part < a.b.length; n++) if (n !== skip) assert.equal((await mine("/upload/part?" + q({ sha256: a.sha256, n }), a.b.subarray(n * part, (n + 1) * part))).status, 200);
	return mine("/upload/whole?" + q({ sha256: a.sha256 }));
}

const one = app(9_000_001);
test("an upload is for the owner only, and nobody sees it before it is shown", async () => {
	const url = "/upload/new?" + q({ sha256: one.sha256, build: 25, version: "0.11.2", bytes: one.b.length });
	assert.equal((await go(url, { method: "POST" })).status, 403);
	assert.equal((await go(url, { method: "POST", headers: { origin: base } })).status, 403);
	assert.equal((await mine(url, undefined, { origin: "https://evil.test" })).status, 403);
	assert.equal((await put(one, 25)).status, 200);
	assert.equal((await go("/version")).status, 404);
	assert.equal((await go(`/part/${one.sha256}/0`)).status, 404);
	assert.equal((await go("/RushStudio.apk")).status, 404);
	assert.equal((await go(`/part/${one.sha256}/0`, { headers: { cookie } })).status, 200, "its owner can check it");
	const html = await (await go("/numbers", { headers: { cookie } })).text();
	assert.ok(html.includes("(build 25)</b>, 9.0 MB, is here. Nobody else can see it yet."));
});
test("wrong parts and odd files are refused", async () => {
	for (const bad of [{ sha256: "x" }, { sha256: one.sha256, build: 0, version: "1", bytes: 5000 }, { sha256: one.sha256, build: 26, version: "<b>", bytes: 5000 }, { sha256: one.sha256, build: 26, version: "1", bytes: 9e9 }]) assert.equal((await mine("/upload/new?" + q(bad))).status, 400);
	const part = (n, body, sha256 = one.sha256) => mine("/upload/part?" + q({ sha256, n }), body);
	assert.equal((await part(0, "short")).status, 400);
	assert.equal((await part(3, "x")).status, 400);
	assert.equal((await part(-1, "x")).status, 400);
	assert.equal((await part(0, "x", "cd".repeat(32))).status, 404);
});
test("shown, it comes whole: in parts for the app, in one piece for a browser", async () => {
	assert.equal((await press({ do: "show", notes: "Updates\nin the app <b>" })).status, 303);
	const v = await said();
	assert.deepEqual(v, { version: "0.11.2", build: 25, notes: "Updates in the app <b>", page: base + "/get", file: { bytes: 9_000_001, sha256: one.sha256, part: 4194304, at: `${base}/part/${one.sha256}/` } });
	const got = [];
	for (let n = 0; n < 3; n++) got.push(Buffer.from(await (await go(new URL(v.file.at).pathname + n)).arrayBuffer()));
	assert.equal(sha(Buffer.concat(got)), one.sha256);
	assert.equal((await go(`/part/${one.sha256}/3`)).status, 404);
	const page = await (await go("/get")).text();
	assert.ok(page.includes('href="/RushStudio.apk">Download</a>') && page.includes(one.sha256) && page.includes("&#60;b&#62;"));

	const r = await go("/RushStudio.apk");
	assert.deepEqual([r.status, r.headers.get("content-length"), r.headers.get("content-type"), r.headers.get("content-disposition")], [200, "9000001", "application/vnd.android.package-archive", 'attachment; filename="RushStudio-0.11.2-25.apk"']);
	assert.equal(sha(Buffer.from(await r.arrayBuffer())), one.sha256);
	const h = await go("/RushStudio.apk", { method: "HEAD" });
	assert.deepEqual([h.status, h.headers.get("content-length")], [200, "9000001"]);
});
test("a browser download carries on in the middle", async () => {
	const tag = (await go("/RushStudio.apk", { method: "HEAD" })).headers.get("etag");
	for (const [ask, from, to] of [["bytes=0-", 0, 9_000_000], ["bytes=5-9", 5, 9], ["bytes=4194300-4194310", 4194300, 4194310], ["bytes=4194304-8388607", 4194304, 8388607], ["bytes=8999999-99999999", 8999999, 9_000_000], ["bytes=-7", 8_999_994, 9_000_000], ["bytes=3000000-", 3_000_000, 9_000_000]]) {
		const r = await go("/RushStudio.apk", { headers: { range: ask, "if-range": tag } });
		assert.deepEqual([r.status, r.headers.get("content-range")], [206, `bytes ${from}-${to}/9000001`], ask);
		assert.ok(Buffer.from(await r.arrayBuffer()).equals(one.b.subarray(from, to + 1)), ask);
	}
	assert.equal((await go("/RushStudio.apk", { headers: { range: "bytes=9000001-" } })).status, 416);
	// The file changed since: from the start.
	const r = await go("/RushStudio.apk", { headers: { range: "bytes=5-9", "if-range": '"other"' } });
	assert.equal(r.status, 200);
	await r.arrayBuffer();
});
test("older versions are only locked by a version that can be fetched, and that can be undone", async () => {
	assert.equal((await said()).oldest, undefined);
	assert.equal((await go("/numbers", { method: "POST", body: "do=must&build=25" })).status, 200);
	assert.equal((await said()).oldest, undefined, "not from outside");
	await press({ do: "must", build: 25 });
	assert.equal((await said()).oldest, 25);
	// A number that would lock out the newest version too is ignored.
	await db.prepare("UPDATE release SET oldest = 99").run();
	assert.equal((await said()).oldest, undefined);
	await press({ do: "must", build: 25 });
	await press({ do: "may", build: 25 });
	assert.equal((await said()).oldest, undefined);
	// A version on another site never locks.
	await db.prepare("INSERT INTO release (build, version, link, oldest) VALUES (26, '0.11.2', 'https://files.example/a.apk', 26)").run();
	await press({ do: "must", build: 26 });
	const v = await said();
	assert.deepEqual([v.build, v.oldest, v.file], [26, undefined, undefined]);
	await db.prepare("DELETE FROM release WHERE build = 26").run();
});
test("the next version, taking it back, and what is thrown away", async () => {
	const kv = await mf.getKVNamespace("FILES");
	const files = async () => new Set((await kv.list()).keys.map((k) => k.name.split("/")[0]));
	assert.equal((await put(app(5000), 25)).status, 409, "that build is out");
	const [two, three, four, never] = [app(5000), app(5_000_000), app(6000), app(7000)];
	await put(never, 27);
	assert.equal((await put(two, 26)).status, 200);
	assert.ok(!(await files()).has(never.sha256), "an upload that was never shown goes when the next one comes");
	await press({ do: "drop" });
	assert.ok(!(await files()).has(two.sha256));
	await put(two, 26);
	await press({ do: "show", notes: "" });
	assert.equal((await said()).build, 26);
	assert.equal((await go(`/part/${one.sha256}/0`)).status, 200, "for people who are in the middle of it");
	await press({ do: "back", build: 26 });
	assert.equal((await said()).build, 25);
	assert.equal((await go(`/part/${two.sha256}/0`)).status, 404);
	await put(three, 27);
	await press({ do: "show" });
	await put(four, 28);
	await press({ do: "show" });
	assert.equal((await said()).build, 28);
	assert.deepEqual(await files(), new Set([three.sha256, four.sha256]), "two versions stay");
	assert.equal((await go(`/part/${one.sha256}/0`)).status, 404);
	assert.equal(sha(Buffer.from(await (await go("/RushStudio.apk")).arrayBuffer())), four.sha256);
});

/** The page's script, with a page that is only as big as it needs. */
async function page(apk) {
	const html = await (await go("/numbers", { headers: { cookie } })).text();
	const script = html.match(/<script nonce="[0-9a-f]+">([\s\S]*)<\/script>/)[1];
	const el = () => ({ style: {}, firstChild: { style: {} }, hidden: true });
	const [said, far, file] = [el(), el(), { files: [{ arrayBuffer: async () => apk.buffer.slice(apk.byteOffset, apk.byteOffset + apk.length) }] }];
	let gone = "";
	const f = (u, i = {}) => go(u, { ...i, headers: { cookie, origin: base } });
	new Function("document", "fetch", "location", "setTimeout", script)({ getElementById: (id) => ({ said, far, file })[id] }, f, { replace: (u) => (gone = u) }, (g) => setTimeout(g, 1));
	await file.onchange();
	return { said: said.textContent, gone };
}
test("the page reads a real app file, and refuses others", { skip: !process.env.APK }, async () => {
	await db.prepare("DELETE FROM release").run();
	const apk = readFileSync(process.env.APK);
	const r = await page(apk);
	assert.equal(r.gone, "/numbers", r.said);
	const d = await db.prepare("SELECT * FROM drafts").first();
	assert.deepEqual([d.sha256, d.bytes, d.whole, d.version], [sha(apk), apk.length, 1, "0.11.2"]);
	assert.ok(d.build > 20 && d.build < 1000);
	await press({ do: "drop" });
	assert.match((await page(randomBytes(5000))).said, /isn't an app file/);
	if (process.env.OTHER_APK) assert.match((await page(readFileSync(process.env.OTHER_APK))).said, /own key/);
});

test("news: a YouTube link is enough, and only the owner can post", async () => {
	const news = async () => (await (await go("/news")).json()).news;
	const all = () => db.prepare("SELECT count(*) AS n FROM news").first("n");
	assert.deepEqual(await news(), []);
	const body = q({ do: "post", link: "https://youtu.be/dQw4w9WgXcQ?si=1", title: "", text: "" });
	await go("/numbers", { method: "POST", body, headers: { origin: base } });
	await mine("/numbers", body, { origin: "https://evil.test" });
	assert.equal(await all(), 0);
	assert.equal((await mine("/numbers", body)).headers.get("location"), "/numbers?news=out#news");
	const [n] = await news();
	assert.equal(n.title, "I built a game <in one day>");
	assert.equal(n.link, "https://youtu.be/dQw4w9WgXcQ?si=1");
	assert.equal(n.picture, `${base}/news/pic/${n.id}`);
	const pic = await go(`/news/pic/${n.id}`);
	assert.equal(pic.headers.get("content-type"), "image/jpeg");
	assert.deepEqual(Buffer.from(await pic.arrayBuffer()), PIC);
	const html = await (await go("/numbers?news=out", { headers: { cookie } })).text();
	assert.ok(html.includes("I built a game &#60;in one day&#62;") && html.includes("It&#39;s out.") | html.includes("It's out."));

	// What can't be posted, and what needs no YouTube.
	const before = asked.length;
	for (const [o, why] of [[{ link: "http://a.b", title: "x" }, "link"], [{ link: "javascript:alert(1)", title: "x" }, "link"], [{ link: "https://a.b", title: " " }, "title"], [{}, "title"]]) assert.equal((await mine("/numbers", q({ do: "post", ...o }))).headers.get("location"), `/numbers?news=${why}#news`);
	await mine("/numbers", q({ do: "post", title: "New update\nis out", text: "Rounds!", link: "https://notyoutube.com/watch?v=dQw4w9WgXcQ" }));
	assert.equal(asked.length, before);
	const two = await news();
	assert.deepEqual([two.length, two[0].title, two[0].text, two[0].picture], [2, "New update is out", "Rounds!", undefined]);

	// Taking it down takes the picture too. Only the newest are told and kept.
	await press({ do: "unpost", id: n.id });
	assert.equal((await go(`/news/pic/${n.id}`)).status, 404);
	assert.deepEqual((await news()).map((x) => x.title), ["New update is out"]);
	for (let i = 0; i < 35; i++) await press({ do: "post", title: "n" + i });
	assert.deepEqual((await news()).map((x) => x.title), ["n34", "n33", "n32", "n31", "n30"]);
	assert.equal(await all(), 30);
	assert.equal((await go("/news/pic/1/../2")).status, 404);
});
