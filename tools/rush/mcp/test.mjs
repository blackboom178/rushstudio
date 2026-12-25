// node --test tools/rush/mcp/test.mjs
// Runs the service in Cloudflare's own runtime on this computer. Needs
// wrangler (its miniflare) and @modelcontextprotocol/sdk: NODE_MODULES says
// which node_modules folder holds them.
import test, { after, before } from "node:test";
import assert from "node:assert/strict";
import { createHash, randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { fileURLToPath, pathToFileURL } from "node:url";
import path from "node:path";

const need = createRequire(path.join(process.env.NODE_MODULES || process.cwd(), "x.js"));
const load = (name) => import(pathToFileURL(need.resolve(name)));
const { Miniflare, Log, LogLevel, convertV4MiniflareOptions } = await load("miniflare").then((m) => m.default ?? m);
const here = path.dirname(fileURLToPath(import.meta.url));

let base, mf;
function start(limits) {
	const rate = (limit, i) => ({ namespace_id: `${i + 1}`, simple: { limit, period: 60 } });
	return new Miniflare(convertV4MiniflareOptions({
		log: new Log(LogLevel.ERROR),
		port: 0,
		workers: [
			{ name: "front", modules: true, compatibilityDate: "2026-12-01", script: readFileSync(path.join(here, "pages.js"), "utf8"), serviceBindings: { RELAY: "relay" } },
			{
				name: "relay",
				modules: true,
				compatibilityDate: "2026-12-01",
				script: readFileSync(path.join(here, "worker.js"), "utf8"),
				durableObjects: { SESSIONS: { className: "Session", useSQLite: true }, CLIENTS: { className: "Client", useSQLite: true } },
				...(limits && { ratelimits: Object.fromEntries(Object.entries(limits).map(([k, v], i) => [k, rate(v, i)])) }),
			},
		],
	}));
}
before(async () => {
	// LIVE=https://… tries the real service instead.
	if (process.env.LIVE) return void (base = process.env.LIVE);
	mf = start();
	base = (await mf.ready).origin;
});
after(() => mf?.dispose());

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const fresh = () => ({ session: randomBytes(8).toString("hex"), token: randomBytes(16).toString("hex") });

/** Stands in for the app. `on` answers calls, `yes` answers approvals. */
function phone({ session, token }, { on, yes, need = true, at = base, headers } = {}) {
	return new Promise((resolve, reject) => {
		const ws = new WebSocket(`${at.replace("http", "ws")}/ws/${session}`, headers && { headers });
		const p = { ws, seen: [], send: (m) => ws.send(JSON.stringify(m)), closed: new Promise((r) => ws.addEventListener("close", r)) };
		p.last = (type) => p.seen.findLast((m) => m.type === type);
		ws.addEventListener("open", () => p.send({ type: "register", session, token, require_token: need, info: {} }));
		ws.addEventListener("error", () => reject(new Error("no line")));
		ws.addEventListener("message", async (e) => {
			const m = JSON.parse(e.data);
			p.seen.push(m);
			if (m.type === "registered") resolve(p);
			if (m.type === "error") reject(new Error(m.message));
			if (m.type === "auth_request" && yes !== undefined) p.send({ type: "auth_decision", auth_id: m.auth_id, approved: yes });
			if (m.type === "request") {
				const { id, method, params } = m.message;
				const given = await on?.(m);
				if (given === null) return;
				const result = given ?? (method === "initialize" ? { protocolVersion: params.protocolVersion ?? "2025-11-25", serverInfo: { name: "rushstudio", version: "1" }, capabilities: { tools: {} } } : method === "tools/list" ? { tools: [{ name: "get_tree", inputSchema: { type: "object" } }] } : { content: [{ type: "text", text: `ran ${params?.name}` }], isError: false });
				p.send({ type: "response", id: m.id, response: { jsonrpc: "2.0", id, result }, initialized: method === "initialize" ? params.clientInfo.name : null });
			}
		});
	});
}
const post = (s, token, body, more = {}) =>
	fetch(`${base}/mcp/${s}`, { method: "POST", headers: { "Content-Type": "application/json", Accept: "application/json, text/event-stream", ...(token && { Authorization: `Bearer ${token}` }), ...more }, body: typeof body === "string" ? body : JSON.stringify(body) });
const tool = (id = 2, name = "get_tree") => ({ jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: {} } });
/** The answer, whether it came at once or as a stream. */
const said = async (r) => {
	const text = await r.text();
	return JSON.parse(/^data: (.*)$/m.exec(text)?.[1] ?? text);
};
const init = { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", clientInfo: { name: "tester" }, capabilities: {} } };

const back = "https://ai.example/callback";
const registerApp = (body = {}) => fetch(`${base}/oauth/register`, { method: "POST", body: JSON.stringify({ client_name: "Claude", redirect_uris: [back], ...body }) });
function pkce() {
	const verifier = randomBytes(32).toString("base64url");
	return { verifier, challenge: createHash("sha256").update(verifier).digest("base64url") };
}
const askUrl = (client, challenge, session, more = {}) =>
	`${base}/oauth/authorize?${new URLSearchParams({ response_type: "code", client_id: client, redirect_uri: back, state: "s1", code_challenge: challenge, code_challenge_method: "S256", ...(session && { resource: `${base}/mcp/${session}` }), ...more })}`;
const trade = (body, headers = {}) => fetch(`${base}/oauth/token`, { method: "POST", headers: { "Content-Type": "application/x-www-form-urlencoded", ...headers }, body: new URLSearchParams(body) });
const field = (html, name) => new RegExp(`name="${name}" value="([^"]*)"`).exec(html)?.[1];
async function connected(s, p) {
	const { client_id } = await (await registerApp()).json();
	const { verifier, challenge } = pkce();
	const html = await (await fetch(askUrl(client_id, challenge, s.session))).text();
	await sleep(process.env.LIVE ? 1200 : 50);
	const st = await (await fetch(`${base}/oauth/status?auth_id=${field(html, "auth_id")}`)).json();
	const code = new URL(st.redirect).searchParams.get("code");
	return { client_id, verifier, code, ...(await (await trade({ grant_type: "authorization_code", code, client_id, redirect_uri: back, code_verifier: verifier })).json()) };
}

test("a call goes to the phone and back", async () => {
	const s = fresh();
	const p = await phone(s);
	assert.equal(p.last("registered").session, s.session);
	const first = await post(s.session, s.token, init);
	assert.equal(first.status, 200);
	const sid = first.headers.get("mcp-session-id");
	assert.match(sid, /^[0-9a-f]{32}$/);
	assert.equal((await first.json()).result.serverInfo.name, "rushstudio");
	assert.equal((await post(s.session, s.token, { jsonrpc: "2.0", method: "notifications/initialized" }, { "Mcp-Session-Id": sid })).status, 202);
	const r = await (await post(s.session, s.token, tool(), { "Mcp-Session-Id": sid })).json();
	assert.equal(r.result.content[0].text, "ran get_tree");
	assert.equal(p.last("request").client, "tester");
	assert.equal(p.last("clients").clients[0].name, "tester");
	const head = { Authorization: `Bearer ${s.token}`, "Mcp-Session-Id": sid };
	assert.equal((await fetch(`${base}/mcp/${s.session}`, { headers: head })).status, 405);
	assert.equal((await fetch(`${base}/mcp/${s.session}`, { method: "HEAD", headers: head })).status, 200);
	assert.equal((await fetch(`${base}/mcp/${s.session}`, { method: "DELETE", headers: head })).status, 200);
	await sleep(process.env.LIVE ? 1200 : 50);
	assert.equal(p.last("clients").clients.length, 0);
	p.ws.close();
});

test("nobody without the token gets in, or learns which sessions exist", async () => {
	const s = fresh();
	const p = await phone(s);
	const there = await post(s.session, "", init);
	const wrong = await post(s.session, "x".repeat(32), init);
	const nowhere = await post(fresh().session, "x".repeat(32), init);
	for (const r of [there, wrong, nowhere]) assert.equal(r.status, 401);
	const texts = [await there.text(), await wrong.text(), await nowhere.text()];
	assert.equal(texts[0], texts[1]);
	assert.equal(texts[0], texts[2]);
	assert.match(there.headers.get("www-authenticate"), new RegExp(`resource_metadata="${base}/.well-known/oauth-protected-resource/mcp/${s.session}"`));
	assert.equal(p.seen.filter((m) => m.type === "request").length, 0);
	p.ws.close();
});

test("a session can't be taken by someone with another token, or from a web page", async () => {
	const s = fresh();
	const p = await phone(s);
	await assert.rejects(phone({ ...s, token: "f".repeat(32) }), /already in use/);
	await assert.rejects(phone({ ...fresh(), token: "short" }), /too short/);
	const page = await fetch(`${base}/ws/${s.session}`, { headers: { Upgrade: "websocket", Origin: "https://evil.example" } }).catch(() => null);
	assert.ok(!page || page.status !== 101);
	const other = fresh();
	const ws = new WebSocket(`${base.replace("http", "ws")}/ws/${other.session}`);
	const answer = await new Promise((r) => {
		ws.onopen = () => ws.send(JSON.stringify({ type: "register", session: s.session, token: s.token }));
		ws.onmessage = (e) => r(JSON.parse(e.data));
	});
	assert.equal(answer.message, "Wrong session id");
	assert.equal((await post(s.session, s.token, init)).status, 200);
	p.ws.close();
});

test("the phone can switch the token off, and change it", async () => {
	const s = fresh();
	const p = await phone(s);
	p.send({ type: "settings", token: "n".repeat(32), require_token: true });
	await sleep(process.env.LIVE ? 1200 : 50);
	assert.equal((await post(s.session, s.token, init)).status, 401);
	assert.equal((await post(s.session, "n".repeat(32), init)).status, 200);
	p.send({ type: "settings", token: "n".repeat(32), require_token: false });
	await sleep(process.env.LIVE ? 1200 : 50);
	assert.equal((await post(s.session, "", init)).status, 200);
	p.ws.close();
});

test("a phone that comes back takes over, and a call waits for it", async () => {
	const s = fresh();
	const one = await phone(s);
	const two = await phone(s);
	await one.closed;
	assert.equal((await post(s.session, s.token, init)).status, 200);
	assert.equal(two.seen.filter((m) => m.type === "request").length, 1);
	two.ws.close();
	await two.closed;
	const waiting = post(s.session, s.token, tool());
	await sleep(500);
	const three = await phone(s);
	assert.equal((await said(await waiting)).result.content[0].text, "ran get_tree");
	three.ws.close();
	await three.closed;
	const r = (await said(await post(s.session, s.token, tool()))).result;
	assert.equal(r.isError, true);
	assert.match(r.content[0].text, /RushStudio isn't connected/);
});

test("a slow tool answers as a stream, and a phone that leaves ends it", async () => {
	const s = fresh();
	const p = await phone(s, { on: async (m) => (m.message.params?.name === "slow" ? (await sleep(2200), undefined) : m.message.params?.name === "never" ? null : undefined) });
	const r = await post(s.session, s.token, tool(7, "slow"));
	assert.match(r.headers.get("content-type"), /event-stream/);
	const text = await r.text();
	assert.match(text, /^: still working/);
	assert.equal(JSON.parse(/data: (.*)/.exec(text)[1]).id, 7);
	const never = post(s.session, s.token, tool(8, "never"));
	await sleep(300);
	p.ws.close();
	assert.match((await said(await never)).result.content[0].text, /went away/);
});

test("the ping is answered, and bad calls are refused", async () => {
	const s = fresh();
	const p = await phone(s);
	p.ws.send('{"type":"ping"}');
	await sleep(process.env.LIVE ? 1200 : 50);
	assert.ok(p.last("pong"));
	assert.equal((await post(s.session, s.token, "nonsense")).status, 400);
	assert.equal((await post(s.session, s.token, "[]")).status, 400);
	assert.equal((await post(s.session, s.token, JSON.stringify({ ...tool(), x: "a".repeat(8 * 1024 * 1024) }))).status, 413);
	const big = await post(s.session, s.token, { ...tool(), x: "a".repeat(5 * 1024 * 1024) });
	assert.equal(big.status, 200);
	p.ws.close();
});

test("OAuth: found, registered, allowed on the phone, traded, refreshed, revoked", async () => {
	const s = fresh();
	const p = await phone(s, { yes: true });
	const about = await (await fetch(`${base}/.well-known/oauth-protected-resource/mcp/${s.session}`)).json();
	assert.equal(about.resource, `${base}/mcp/${s.session}`);
	const server = await (await fetch(`${about.authorization_servers[0]}/.well-known/oauth-authorization-server`)).json();
	assert.deepEqual(server.code_challenge_methods_supported, ["S256"]);

	const got = await connected(s, p);
	assert.equal(p.last("auth_request").client_name, "Claude (ai.example)");
	assert.equal(got.token_type, "Bearer");
	assert.equal((await post(s.session, got.access_token, init)).status, 200);
	assert.equal(p.last("clients").oauth_clients[0].name, "Claude (ai.example)");
	// A code works once.
	assert.equal((await trade({ grant_type: "authorization_code", code: got.code, client_id: got.client_id, redirect_uri: back, code_verifier: got.verifier })).status, 400);
	// Its token opens no other session.
	const other = fresh();
	const q = await phone(other);
	assert.equal((await post(other.session, got.access_token, init)).status, 401);
	q.ws.close();
	const again = await (await trade({ grant_type: "refresh_token", refresh_token: got.refresh_token, client_id: got.client_id })).json();
	assert.equal((await post(s.session, again.access_token, init)).status, 200);
	assert.equal((await trade({ grant_type: "refresh_token", refresh_token: got.refresh_token, client_id: "rsc_" + "0".repeat(32) })).status, 401);
	// A refresh token isn't a key to the session.
	assert.equal((await post(s.session, got.refresh_token, init)).status, 401);
	p.send({ type: "revoke_client", client_id: got.client_id });
	await sleep(process.env.LIVE ? 1200 : 50);
	assert.equal((await post(s.session, again.access_token, init)).status, 401);
	assert.equal((await trade({ grant_type: "refresh_token", refresh_token: got.refresh_token, client_id: got.client_id })).status, 400);
	assert.equal(p.last("clients").oauth_clients.length, 0);
	p.ws.close();
});

test("OAuth: a no, a wrong verifier, another app's code and no PKCE all fail", async () => {
	const s = fresh();
	const p = await phone(s, { yes: false });
	const { client_id } = await (await registerApp()).json();
	const { challenge } = pkce();
	const html = await (await fetch(askUrl(client_id, challenge, s.session))).text();
	await sleep(process.env.LIVE ? 1200 : 50);
	const st = await (await fetch(`${base}/oauth/status?auth_id=${field(html, "auth_id")}`)).json();
	assert.equal(st.status, "denied");
	assert.equal(new URL(st.redirect).searchParams.get("error"), "access_denied");
	p.ws.close();
	await p.closed;
	const p2 = await phone(s, { yes: true });
	const code = async () => {
		const page = await (await fetch(askUrl(client_id, challenge, s.session))).text();
		await sleep(process.env.LIVE ? 1200 : 50);
		return new URL((await (await fetch(`${base}/oauth/status?auth_id=${field(page, "auth_id")}`)).json()).redirect).searchParams.get("code");
	};
	assert.equal((await trade({ grant_type: "authorization_code", code: await code(), client_id, redirect_uri: back, code_verifier: "wrong" })).status, 400);
	const { client_id: thief } = await (await registerApp()).json();
	assert.equal((await trade({ grant_type: "authorization_code", code: await code(), client_id: thief, redirect_uri: back, code_verifier: "wrong" })).status, 400);
	assert.equal((await fetch(askUrl(client_id, "", s.session))).status, 400);
	assert.equal((await fetch(askUrl(client_id, challenge, s.session, { code_challenge_method: "plain" }))).status, 400);
	assert.equal((await fetch(askUrl(client_id, challenge, s.session, { redirect_uri: "https://evil.example/" }))).status, 400);
	for (const bad of ["javascript:alert(1)", "http://evil.example/", "https://a:b@ai.example/", "data:text/html,x"]) assert.equal((await registerApp({ redirect_uris: [bad] })).status, 400);
	p2.ws.close();
});

test("OAuth by hand: the link and the token typed on the page", async () => {
	const s = fresh();
	const p = await phone(s);
	const { client_id } = await (await registerApp({ client_name: '<img src=x onerror="1">' })).json();
	const { verifier, challenge } = pkce();
	const res = await fetch(askUrl(client_id, challenge, ""));
	const html = await res.text();
	assert.ok(!html.includes("<img"));
	assert.match(res.headers.get("content-security-policy"), /frame-ancestors 'none'/);
	assert.match(html, /ai\.example/);
	const send = (typed_session, token, action = "allow") => fetch(`${base}/oauth/authorize`, { method: "POST", redirect: "manual", body: new URLSearchParams({ client_id, redirect_uri: back, state: "s1", code_challenge: challenge, typed_session, token, action }) });
	assert.equal((await send(`${base}/mcp/${s.session}`, "wrong")).status, 403);
	assert.equal((await send(`https://evil.example/mcp/${s.session}`, s.token)).status, 403);
	assert.equal((await send(fresh().session, s.token)).status, 403);
	const no = await send("", "", "deny");
	assert.match(no.headers.get("location"), /error=access_denied/);
	const ok = await send(`${base}/mcp/${s.session}`, s.token);
	assert.equal(ok.status, 302);
	const to = new URL(ok.headers.get("location"));
	assert.equal(to.searchParams.get("state"), "s1");
	assert.equal(to.searchParams.get("iss"), base);
	const got = await (await trade({ grant_type: "authorization_code", code: to.searchParams.get("code"), client_id, redirect_uri: back, code_verifier: verifier })).json();
	assert.equal((await post(s.session, got.access_token, init)).status, 200);
	p.ws.close();
});

test("an app with a secret has to show it", async () => {
	const s = fresh();
	const p = await phone(s, { yes: true });
	const app = await (await registerApp({ token_endpoint_auth_method: "client_secret_basic" })).json();
	assert.match(app.client_secret, /^rscs_/);
	const { verifier, challenge } = pkce();
	const page = await (await fetch(askUrl(app.client_id, challenge, s.session))).text();
	await sleep(process.env.LIVE ? 1200 : 50);
	const code = new URL((await (await fetch(`${base}/oauth/status?auth_id=${field(page, "auth_id")}`)).json()).redirect).searchParams.get("code");
	const body = { grant_type: "authorization_code", code, redirect_uri: back, code_verifier: verifier };
	assert.equal((await trade({ ...body, client_id: app.client_id })).status, 401);
	const basic = { Authorization: `Basic ${Buffer.from(`${app.client_id}:${app.client_secret}`).toString("base64")}` };
	assert.equal((await trade(body, basic)).status, 200);
	p.ws.close();
});

test("the official MCP client connects, with OAuth, and calls a tool", async () => {
	const { Client } = await load("@modelcontextprotocol/sdk/client/index.js");
	const { StreamableHTTPClientTransport } = await load("@modelcontextprotocol/sdk/client/streamableHttp.js");
	const s = fresh();
	const p = await phone(s, { yes: true });
	let info, tokens, verifier, asked;
	const authProvider = {
		redirectUrl: back,
		clientMetadata: { client_name: "Claude", redirect_uris: [back], token_endpoint_auth_method: "none" },
		clientInformation: () => info,
		saveClientInformation: (i) => void (info = i),
		tokens: () => tokens,
		saveTokens: (t) => void (tokens = t),
		saveCodeVerifier: (v) => void (verifier = v),
		codeVerifier: () => verifier,
		redirectToAuthorization: (u) => void (asked = u),
	};
	const url = new URL(`${base}/mcp/${s.session}`);
	const first = new StreamableHTTPClientTransport(url, { authProvider });
	await assert.rejects(new Client({ name: "Claude", version: "1" }).connect(first), /Unauthorized/i);
	const html = await (await fetch(asked)).text();
	await sleep(process.env.LIVE ? 1200 : 50);
	const st = await (await fetch(`${base}/oauth/status?auth_id=${field(html, "auth_id")}`)).json();
	await first.finishAuth(new URL(st.redirect).searchParams.get("code"));
	const c = new Client({ name: "Claude", version: "1" });
	await c.connect(new StreamableHTTPClientTransport(url, { authProvider }));
	assert.equal(c.getServerVersion().name, "rushstudio");
	assert.equal((await c.listTools()).tools[0].name, "get_tree");
	assert.equal((await c.callTool({ name: "get_tree", arguments: {} })).content[0].text, "ran get_tree");
	await c.close();
	p.ws.close();
});

test("too many wrong tokens are slowed down, the right one isn't", async () => {
	const tight = start({ LIMIT_ALL: 1000, LIMIT_LINES: 100, LIMIT_WRONG: 5, LIMIT_REGISTER: 3 });
	const at = (await tight.ready).origin;
	try {
		const s = fresh();
		const p = await phone(s, { at });
		const go = (token) => fetch(`${at}/mcp/${s.session}`, { method: "POST", headers: { Authorization: `Bearer ${token}` }, body: JSON.stringify(init) });
		const got = [];
		for (let i = 0; i < 9; i++) got.push((await go("w".repeat(32))).status);
		assert.ok(got.includes(429), got.join());
		assert.equal((await go(s.token)).status, 200);
		p.ws.close();
	} finally {
		await tight.dispose();
	}
});
