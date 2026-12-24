// The small service behind two buttons in RushStudio: "is there a newer
// version?" and "report a problem". It runs as a Cloudflare Pages project with
// one D1 database (schema.sql). README.md says how to read reports and how to
// announce a version.
//
// It keeps the text of a report, exactly as its sender saw it, and the time.
// No address, no account, no cookie, nothing about who sent it.

const MOST_BYTES = 16 * 1024; // of one request
const MOST_LETTERS = 2600; // of one report
const MOST_A_DAY = 150; // reports, from everyone together
const MOST_KEPT = 3000; // reports waiting to be read
const MOST_EACH = 5; // reports from one sender in ten minutes
const TEN_MINUTES = 600;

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

/**
 * Has this sender sent a lot just now? Senders fall into 65,536 numbered
 * boxes that change every day, so a box says nothing about who is in it. The
 * box numbers of the last ten minutes are kept, and older ones are deleted.
 */
async function tooOften(request, env) {
	const from = request.headers.get("CF-Connecting-IP") || "";
	const day = new Date().toISOString().slice(0, 10);
	const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(day + " rushstudio " + from)));
	await env.DB.prepare("DELETE FROM recent WHERE at < unixepoch() - ?1").bind(TEN_MINUTES).run();
	const done = await env.DB.prepare("INSERT INTO recent (box, at) SELECT ?1, unixepoch() WHERE (SELECT count(*) FROM recent WHERE box = ?1) < ?2")
		.bind(hash[0] * 256 + hash[1], MOST_EACH)
		.run();
	return done.meta.changes !== 1;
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

async function version(env) {
	const r = await env.DB.prepare("SELECT version, build, notes, page FROM release ORDER BY build DESC LIMIT 1").first();
	return r ? answer(200, { version: r.version, build: r.build, notes: r.notes || "", page: r.page || null }) : answer(404, { error: "none yet" });
}

export default {
	async fetch(request, env) {
		const { pathname } = new URL(request.url);
		try {
			if (pathname === "/version" && request.method === "GET") return await version(env);
			if (pathname === "/problem" && request.method === "POST") return await problem(request, env);
		} catch {
			return answer(503, { error: "not now" });
		}
		return answer(404, { error: "nothing here" });
	},
};
