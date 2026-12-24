// node --test tools/rush/service/test.mjs   (Node 22.5 or newer)
import assert from "node:assert";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import worker from "./worker.js";

function world() {
	const db = new DatabaseSync(":memory:");
	db.exec(readFileSync(new URL("schema.sql", import.meta.url), "utf8"));
	const DB = {
		prepare: (sql) => {
			const s = db.prepare(sql);
			const go = (...a) => ({
				run: async () => (/^\s*(SELECT|WITH)/.test(sql) ? { results: s.all(...a), meta: { changes: 0 } } : { results: [], meta: { changes: Number(s.run(...a).changes) } }),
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
	const send = (path, init, ip = "1.1.1.1") => {
		// (Node's Request drops a Cookie and an Origin header, so they go in by hand.)
		const r = new Request(`https://x.test${path}`, { ...init, headers: {} });
		const head = { "cf-connecting-ip": ip, ...init?.headers };
		return worker.fetch({ url: r.url, method: r.method, body: r.body, headers: { get: (k) => head[k.toLowerCase()] ?? null } }, { DB });
	};
	const count = (m, ip) => send("/count", { method: "POST", body: JSON.stringify(m) }, ip);
	const press = (path, body, cookie, origin = "https://x.test") => send(path, { method: "POST", body, headers: { origin, cookie } });
	const report = (content, ip) => send("/problem", { method: "POST", body: JSON.stringify({ content }) }, ip);
	return { db, send, report, count, press };
}

test("a report is kept word for word, with nothing about its sender", async () => {
	const { db, report } = world();
	assert.equal((await report("It closed\nPhone: Pixel 8")).status, 204);
	const [row] = db.prepare("SELECT * FROM reports").all();
	assert.deepEqual(Object.keys(row), ["id", "sent_at", "text"]);
	assert.equal(row.text, "It closed\nPhone: Pixel 8");
});
test("empty, wrong and oversized reports are refused", async () => {
	const { db, send, report } = world();
	assert.equal((await report("  ")).status, 400);
	assert.equal((await report(5)).status, 400);
	assert.equal((await send("/problem", { method: "POST", body: "hello" })).status, 400);
	assert.equal((await send("/problem", { method: "POST" })).status, 400);
	assert.equal((await report("a".repeat(2601))).status, 413);
	assert.equal((await report("a".repeat(20000))).status, 413);
	assert.equal(db.prepare("SELECT count(*) n FROM reports").get().n, 0);
});
test("one sender can't flood it, and neither can many", async () => {
	const { db, report } = world();
	for (let i = 0; i < 5; i++) assert.equal((await report("again")).status, 204);
	assert.equal((await report("again")).status, 429);
	assert.equal((await report("someone else", "2.2.2.2")).status, 204);
	for (let i = 0; i < 200; i++) await report("many", `3.3.3.${i}`);
	assert.equal(db.prepare("SELECT count(*) n FROM reports").get().n, 150);
	// Ten minutes later the first sender is welcome again (tomorrow: the day is full).
	db.exec("UPDATE recent SET at = at - 700; DELETE FROM reports");
	assert.equal((await report("again")).status, 204);
	assert.equal(db.prepare("SELECT count(*) n FROM recent").get().n, 1);
});
test("the version is the newest one announced", async () => {
	const { db, send } = world();
	assert.equal((await send("/version")).status, 404);
	db.exec("INSERT INTO release (build, version, notes) VALUES (21, '0.11.2', NULL), (30, '0.12', 'More')");
	const said = async () => (await send("/version")).json();
	assert.deepEqual(await said(), { version: "0.12", build: 30, notes: "More", page: null });
	assert.equal((await send("/get")).status, 404);
	// The link can change without the app, and only a plain https one counts.
	db.exec("UPDATE release SET link = 'https://files.example/a.apk', bytes = 43106823, sha256 = '" + "ab".repeat(32) + "', notes = '<b>More</b>'");
	assert.equal((await said()).page, "https://x.test/get");
	const html = await (await send("/get")).text();
	for (const part of ["Version 0.12", "43.1 MB", 'href="https://files.example/a.apk"', "ab".repeat(32), "&#60;b&#62;More"]) assert.ok(html.includes(part), part);
	for (const bad of ["javascript:alert(1)", "http://files.example/a", 'https://a"onclick="b', ""]) {
		db.prepare("UPDATE release SET link = ?").run(bad);
		assert.equal((await said()).page, null, bad);
		assert.equal((await send("/get")).status, 404, bad);
	}
});
test("nothing can be read from outside", async () => {
	const { send, report } = world();
	await report("secret");
	for (const [p, method] of [["/", "GET"], ["/count", "GET"], ["/open", "GET"], ["/problem", "GET"], ["/reports", "GET"], ["/count/a", "GET"], ["/version", "POST"], ["/problem", "OPTIONS"], ["/problem", "DELETE"]]) {
		const r = await send(p, { method });
		assert.equal(r.status, 404, p);
		assert.ok(!(await r.text()).includes("secret"));
	}
});

const n = (i) => i.toString(16).padStart(32, "0");
test("a phone counts once, however often its message comes", async () => {
	const { db, count } = world();
	assert.equal((await count({ new: true, once: n(1) })).status, 204);
	assert.equal((await count({ new: true, once: n(1) })).status, 204);
	assert.equal((await count({ new: false, once: n(2) })).status, 204);
	const rows = db.prepare("SELECT people, fresh FROM days").all();
	assert.deepEqual({ ...rows[0] }, { people: 2, fresh: 1 });
	assert.equal(rows.length, 1);
	// What stays: two counters, and numbers that are gone in two days.
	assert.deepEqual(db.prepare("SELECT * FROM once").all().map((r) => Object.keys(r).join()), ["n,day", "n,day"]);
	db.exec("UPDATE once SET day = date('now', '-3 days')");
	await count({ new: false, once: n(3) });
	assert.equal(db.prepare("SELECT count(*) n FROM once").get().n, 1);
});
test("made-up counts are refused or limited", async () => {
	const { db, send, count } = world();
	for (const bad of [{}, { new: 1, once: n(1) }, { new: true }, { new: true, once: "x" }, { new: true, once: n(1) + "0" }, null, 5]) assert.equal((await count(bad)).status, 400, JSON.stringify(bad));
	assert.equal((await send("/count", { method: "POST", body: "{" })).status, 400);
	let ok = 0;
	for (let i = 0; i < 60; i++) ok += (await count({ new: true, once: n(100 + i) }, `2001:db8:1:2::${i.toString(16)}`)).status === 204;
	assert.equal(ok, 40, "one home with many long addresses is one sender");
	assert.equal((await count({ new: true, once: n(999) }, "2001:db8:1:3::1")).status, 204);
	// A flood of counts doesn't shut out problem reports.
	db.exec("UPDATE days SET people = 15000");
	await count({ new: true, once: n(1000) }, "9.9.9.9");
	assert.equal(db.prepare("SELECT people FROM days").get().people, 15000);
});
test("the page opens once per link, then only for that browser", async () => {
	const { db, send, count, press } = world();
	await count({ new: true, once: n(1) });
	const word = "ab".repeat(24);
	const mark = Buffer.from(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(word))).toString("hex");
	db.prepare("INSERT INTO doors VALUES (?, 'link', unixepoch() + 60)").run(mark);
	const closed = async (r) => assert.ok(!(await r.text()).includes("All users"));
	await closed(await send("/numbers"));
	await closed(await send("/numbers", { headers: { cookie: "__Host-rush=" + word } })); // a link is not a key
	await closed(await press("/open", "key=" + word, "", "https://evil.test"));
	await closed(await press("/open", "key=" + "cd".repeat(24)));
	const r = await press("/open", "key=" + word);
	assert.equal(r.status, 303);
	const set = r.headers.get("Set-Cookie");
	assert.match(set, /^__Host-rush=[0-9a-f]{48}; Path=\/; Max-Age=\d+; Secure; HttpOnly; SameSite=Lax$/);
	const cookie = set.split(";")[0];
	assert.ok(!JSON.stringify(db.prepare("SELECT * FROM doors").all()).includes(cookie.slice(12)), "only a fingerprint is kept");
	assert.equal((await press("/open", "key=" + word)).status, 403, "used up");
	const html = await (await send("/numbers", { headers: { cookie } })).text();
	assert.ok(html.includes("All users</small><b>1</b>"));
	// Another device: a new link from the page. Another site can't press for him.
	await closed(await press("/numbers", "do=link", cookie, "https://evil.test"));
	const next = (await (await press("/numbers", "do=link", cookie)).text()).match(/numbers#([0-9a-f]{48})/)[1];
	assert.equal((await press("/open", "key=" + next)).status, 303);
	assert.equal((await press("/numbers", "do=leave", cookie)).status, 303);
	await closed(await send("/numbers", { headers: { cookie } }));
	db.exec("UPDATE doors SET until = 0");
	await closed(await send("/numbers", { headers: { cookie } }));
});
