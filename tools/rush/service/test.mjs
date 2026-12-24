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
			const go = (...a) => ({ run: async () => ({ meta: { changes: Number(s.run(...a).changes) } }), first: async () => s.get(...a) ?? null });
			return { ...go(), bind: go };
		},
	};
	const send = (path, init, ip = "1.1.1.1") => worker.fetch(new Request(`https://x.test${path}`, { ...init, headers: { "CF-Connecting-IP": ip } }), { DB });
	const report = (content, ip) => send("/problem", { method: "POST", body: JSON.stringify({ content }) }, ip);
	return { db, send, report };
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
	db.exec("INSERT INTO release VALUES (21, '0.11.2', NULL, NULL), (30, '0.12', 'More', 'https://x.test/get')");
	assert.deepEqual(await (await send("/version")).json(), { version: "0.12", build: 30, notes: "More", page: "https://x.test/get" });
});
test("nothing can be read from outside", async () => {
	const { send, report } = world();
	await report("secret");
	for (const [p, method] of [["/", "GET"], ["/problem", "GET"], ["/reports", "GET"], ["/count/a", "GET"], ["/version", "POST"], ["/problem", "OPTIONS"], ["/problem", "DELETE"]]) {
		const r = await send(p, { method });
		assert.equal(r.status, 404, p);
		assert.ok(!(await r.text()).includes("secret"));
	}
});
