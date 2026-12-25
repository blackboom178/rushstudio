// The way in for AI apps on other devices. RushStudio on a phone has no
// address of its own, so it dials out to here and stays on the line; an AI
// app calls https://…/mcp/<session> and its calls go down that line.
//
//   phone    wss://…/ws/<session>          registers with its token
//   AI app   POST https://…/mcp/<session>  with that token, or with one that
//            OAuth 2.1 gave it after the person said yes on the phone
//
// Rewritten for Cloudflare Workers from scripts/mcp-relay.mjs (© the Rustudio
// contributors, GPL-3.0-only), which does the same on a server of its own.
// Changed December 2026 by Rushverse: one Durable Object for each session,
// sleeping lines, tokens kept only as hashes, the address an app returns to
// shown to the person, limits. README.md says how it runs.
//
// It keeps no names, places, addresses or tool calls. A session it holds is
// forgotten 15 minutes after the phone hangs up, or when its last approval
// runs out.
import { DurableObject } from "cloudflare:workers";

const MINUTE = 60_000;
const MOST_BODY = 8 * 1024 * 1024; // of one call
const MOST_ANSWER = 24 * 1024 * 1024; // of one answer from the phone
const MOST_CALLS = 16; // at once, in one session
const MOST_LINES = 4; // open sockets of one session, while a new one takes over
const MOST_PENDING = 10; // approvals waiting in one session
const MOST_GRANTS = 40; // approved apps in one session
const CALL_LASTS = 10 * MINUTE;
const STREAM_AFTER = 1500; // a slower tool answers as a stream
const STREAM_BEAT = 8000;
const COMES_BACK = 2500; // how long a call waits for a phone that is just reconnecting
const SILENT = 75_000; // the phone says "ping" every 25 s
const APPROVAL_LASTS = 5 * MINUTE;
const ACCESS_LASTS = 60 * MINUTE;
const REFRESH_LASTS = 30 * 24 * 60 * MINUTE;
const FORGET_AFTER = 15 * MINUTE;
const CLIENT_LASTS = 90 * 24 * 60 * MINUTE;

const SID = "[a-zA-Z0-9_-]{8,64}";
const CALLS = new RegExp(`^/mcp/(${SID})(?:/mcp)?/?$`);
const LINE = new RegExp(`^/ws/(${SID})$`);
const SESSION = new RegExp(`^${SID}$`);
const PING = '{"type":"ping"}';

const hexOf = (bytes) => [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");
const random = (n) => hexOf(crypto.getRandomValues(new Uint8Array(n)));
const digest = async (text) => new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)));
const hash = async (text) => hexOf(await digest(text));
const base64url = (bytes) => btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
const escape = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const after = (ms) => new Promise((done) => setTimeout(done, ms));

function same(a, b) {
	if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) return false;
	let d = 0;
	for (let i = 0; i < a.length; i++) d |= a.charCodeAt(i) ^ b.charCodeAt(i);
	return d === 0;
}

const cors = (request) => ({
	"Access-Control-Allow-Origin": request.headers.get("Origin") || "*",
	"Access-Control-Allow-Methods": "GET, HEAD, POST, DELETE, OPTIONS",
	"Access-Control-Allow-Headers": "Authorization, Content-Type, Accept, Mcp-Session-Id, Mcp-Protocol-Version, Last-Event-ID",
	"Access-Control-Expose-Headers": "Mcp-Session-Id, Mcp-Protocol-Version, WWW-Authenticate",
	"Access-Control-Max-Age": "86400",
	Vary: "Origin",
});

function json(request, status, body, more = {}) {
	return new Response(request.method === "HEAD" ? null : JSON.stringify(body), {
		status,
		headers: { "Content-Type": "application/json; charset=utf-8", "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff", ...cors(request), ...more },
	});
}

const bare = (request, status, more = {}) => new Response(null, { status, headers: { "Cache-Control": "no-store", ...cors(request), ...more } });
const slow = (request) => json(request, 429, { error: "too many requests, try again in a minute" }, { "Retry-After": "60" });

/** The body as text, or null when it is longer than allowed. */
async function read(request, most) {
	if (Number(request.headers.get("Content-Length") || 0) > most) return null;
	const decoder = new TextDecoder();
	let size = 0;
	let text = "";
	for (const reader = request.body?.getReader(); reader; ) {
		const { done, value } = await reader.read();
		if (done) break;
		size += value.length;
		if (size > most) {
			await reader.cancel();
			return null;
		}
		text += decoder.decode(value, { stream: true });
	}
	return text + decoder.decode();
}

/** One sender: an address, or the block of long addresses a home or phone gets. */
function sender(request) {
	const ip = request.headers.get("CF-Connecting-IP") || "";
	if (!ip.includes(":")) return ip;
	const [head, tail] = ip.split("::");
	const a = head ? head.split(":") : [];
	const b = tail ? tail.split(":") : [];
	const all = tail === undefined ? a : [...a, ...Array(Math.max(0, 8 - a.length - b.length)).fill("0"), ...b];
	return all.slice(0, 4).join(":");
}

const within = async (limit, key) => !limit || (await limit.limit({ key })).success;

/** An address an AI app may be sent back to. */
function wayBack(raw) {
	try {
		const u = new URL(raw);
		if (["javascript:", "data:", "vbscript:", "blob:", "file:", "about:", "ws:", "wss:", "view-source:"].includes(u.protocol)) return null;
		if (u.username || u.password || u.hash) return null;
		if (u.protocol === "http:" && !["localhost", "127.0.0.1", "[::1]"].includes(u.hostname)) return null;
		return u;
	} catch {
		return null;
	}
}
const place = (u) => (u.protocol === "https:" || u.protocol === "http:" ? u.hostname : u.protocol.replace(":", ""));

/** The same address; an app on the person's own computer may change its port. */
function matches(listed, asked) {
	if (listed === asked) return true;
	const [a, b] = [wayBack(listed), wayBack(asked)];
	return Boolean(a && b && a.protocol === "http:" && b.protocol === "http:" && a.hostname === b.hostname && a.pathname === b.pathname && a.search === b.search);
}

/**
 * Who is asking, in words the person can judge. Anyone can call themselves
 * "Claude", so the name always comes with where the answer goes.
 */
async function asker(env, clientId, redirect) {
	const to = wayBack(redirect);
	if (!to) return { error: "This app gave no address to come back to." };
	const named = (name) => {
		const clean = String(name || "").replace(/[\u0000-\u001f\u007f\u200b-\u200f\u202a-\u202e\u2066-\u2069]/g, "").trim().slice(0, 60);
		return clean && clean !== place(to) ? `${clean} (${place(to)})` : place(to);
	};
	if (clientId.startsWith("rsc_")) {
		const c = await env.CLIENTS.getByName(clientId).look();
		if (!c) return { error: "This app has to connect again from the start." };
		if (!c.redirects.some((r) => matches(r, redirect))) return { error: "The address to come back to isn't one this app gave before." };
		return { name: named(c.name), secret: Boolean(c.secret) };
	}
	// MCP also lets the id be the address of a page about the app.
	if (clientId.startsWith("https://") && wayBack(clientId)) {
		const about = await fetch(clientId, { headers: { Accept: "application/json" }, redirect: "manual", signal: AbortSignal.timeout(5000) })
			.then(async (r) => (r.ok ? JSON.parse((await read(r, 32 * 1024)) || "null") : null))
			.catch(() => null);
		if (about && about.client_id === clientId) {
			if (!Array.isArray(about.redirect_uris) || !about.redirect_uris.some((r) => matches(String(r), redirect))) return { error: "The address to come back to isn't one this app lists." };
			return { name: named(about.client_name) };
		}
	}
	if (to.protocol !== "https:" && to.protocol !== "http:") return { error: "This app has to register first." };
	return { name: place(to) };
}

// ── Pages ────────────────────────────────────────────────────────────────────

const LOOK = `:root{color-scheme:light dark;--bg:#f2f3f7;--card:#fff;--ink:#14171e;--dim:#5b6270;--line:#dfe2ea;--blue:#1f5eff;--quiet:#e9ebf1;--bad:#b3261e}
@media(prefers-color-scheme:dark){:root{--bg:#0b0c0f;--card:#17191e;--ink:#f5f6f8;--dim:#9ba1ac;--line:#2c3038;--blue:#2d69ff;--quiet:#262a32;--bad:#ff8a80}}
*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;padding:20px;background:var(--bg);color:var(--ink);font:16px/1.5 system-ui,-apple-system,Roboto,sans-serif}
main{width:100%;max-width:420px;background:var(--card);border:1px solid var(--line);border-radius:24px;padding:24px;overflow-wrap:anywhere}
h1{font-size:22px;line-height:1.25;letter-spacing:-.01em;margin:0 0 8px}p{margin:8px 0;color:var(--dim)}b{color:var(--ink)}
label{display:block;margin:16px 0 6px;font-size:14px;color:var(--dim)}
input{width:100%;height:48px;padding:0 14px;border-radius:14px;border:1px solid var(--line);background:var(--bg);color:var(--ink);font:16px ui-monospace,monospace}
.row{display:flex;gap:10px;margin-top:20px}button{flex:1;height:48px;border:0;border-radius:14px;font:600 16px system-ui,sans-serif;cursor:pointer}
.yes{background:var(--blue);color:#fff}.no{background:var(--quiet);color:var(--ink)}[role=alert]{color:var(--bad)}
input:focus-visible,button:focus-visible{outline:2px solid var(--blue);outline-offset:2px}`;

function page(status, body, { script = "", to = null } = {}) {
	const nonce = random(16);
	const back = to ? (to.protocol === "https:" || to.protocol === "http:" ? to.origin : to.protocol) : "";
	return new Response(
		`<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>Connect to RushStudio</title><style nonce="${nonce}">${LOOK}</style></head><body><main>${body}</main>${script && `<script nonce="${nonce}">${script}</script>`}</body></html>`,
		{
			status,
			headers: {
				"Content-Type": "text/html; charset=utf-8",
				"Cache-Control": "no-store",
				"Referrer-Policy": "no-referrer",
				"X-Content-Type-Options": "nosniff",
				"X-Frame-Options": "DENY",
				"Content-Security-Policy": `default-src 'none'; style-src 'nonce-${nonce}'; script-src 'nonce-${nonce}'; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'self' ${back}`.trim(),
			},
		},
	);
}

const sorry = (status, title, text) => page(status, `<h1>${escape(title)}</h1><p>${escape(text)}</p>`);

/** The question. `ask` holds what the app asked for; the form carries it along. */
function consent(ask, { status = 200, error = "", typed = "", online = false, id = "" } = {}) {
	const hidden = Object.entries({ client_id: ask.client, redirect_uri: ask.redirect, state: ask.state, code_challenge: ask.challenge, session: ask.session, auth_id: id })
		.map(([k, v]) => `<input type="hidden" name="${k}" value="${escape(v)}">`)
		.join("");
	return page(
		status,
		`<h1>Let ${escape(ask.name)} into RushStudio?</h1>
<p>It can look at the game you have open and change it, with the tools you left on.</p>
${error && `<p role="alert">${escape(error)}</p>`}
${online ? `<p><b>Tap Approve in RushStudio on your phone.</b> Or type your token here.</p>` : ""}
<form method="POST" action="/oauth/authorize">${hidden}
${ask.session ? "" : `<label for="s">Your MCP link</label><input id="s" name="typed_session" required autocomplete="off" autocapitalize="none" spellcheck="false" value="${escape(typed)}" placeholder="MCP, Connect, Copy URL">`}
<label for="t">Your token</label><input id="t" name="token" type="password" autocomplete="off" placeholder="MCP, Connect, Copy Token">
<div class="row"><button class="no" name="action" value="deny" formnovalidate>Don't allow</button><button class="yes" name="action" value="allow">Allow</button></div></form>`,
		{
			to: wayBack(ask.redirect),
			script: online && id ? `const t=setInterval(async()=>{try{const r=await fetch('/oauth/status?auth_id=${encodeURIComponent(id)}');if(r.status===404)return clearInterval(t);const j=await r.json();if(j.redirect){clearInterval(t);location.href=j.redirect}}catch{}},2000);` : "",
		},
	);
}

function goBack(redirect, fields) {
	const u = new URL(redirect);
	for (const [k, v] of Object.entries(fields)) if (v) u.searchParams.set(k, v);
	return u.toString();
}
const leave = (to) => new Response(null, { status: 302, headers: { Location: to, "Cache-Control": "no-store", "Referrer-Policy": "no-referrer" } });

/** The session in a link the person copied, or in what an app asks for. */
function sessionIn(value, origin) {
	const v = String(value || "").trim();
	if (SESSION.test(v)) return v;
	try {
		const u = new URL(v);
		return u.origin === origin ? CALLS.exec(u.pathname)?.[1] || "" : "";
	} catch {
		return "";
	}
}

// ── OAuth 2.1, for AI apps that can't be given a token by hand ───────────────

async function register(request, env) {
	if (!(await within(env.LIMIT_REGISTER, sender(request)))) return slow(request);
	let b;
	try {
		b = JSON.parse(await read(request, 32 * 1024));
	} catch {}
	const redirects = Array.isArray(b?.redirect_uris) ? b.redirect_uris.filter((u) => typeof u === "string" && u.length < 1024 && wayBack(u)).slice(0, 10) : [];
	if (!redirects.length) return json(request, 400, { error: "invalid_redirect_uri" });
	const id = `rsc_${random(16)}`;
	const name = String(b.client_name || "").slice(0, 80);
	const how = ["client_secret_post", "client_secret_basic"].includes(b.token_endpoint_auth_method) ? b.token_endpoint_auth_method : "none";
	const secret = how === "none" ? "" : `rscs_${random(24)}`;
	await env.CLIENTS.getByName(id).keep({ name, redirects, secret: secret && (await hash(secret)) });
	return json(request, 201, {
		client_id: id,
		client_name: name || "AI app",
		redirect_uris: redirects,
		grant_types: ["authorization_code", "refresh_token"],
		response_types: ["code"],
		token_endpoint_auth_method: how,
		client_id_issued_at: Math.floor(Date.now() / 1000),
		...(secret && { client_secret: secret, client_secret_expires_at: 0 }),
	});
}

async function authorize(request, env, url, origin) {
	const posted = request.method === "POST" ? new URLSearchParams((await read(request, 16 * 1024)) || "") : null;
	const q = posted || url.searchParams;
	const get = (k) => (q.get(k) || "").slice(0, 2048);
	const ask = { client: get("client_id"), redirect: get("redirect_uri"), state: get("state"), challenge: get("code_challenge") };
	if (!posted && get("response_type") !== "code") return sorry(400, "This link isn't complete", "Start again in your AI app.");
	const who = await asker(env, ask.client, ask.redirect);
	if (who.error) return sorry(400, "This app can't connect", who.error);
	if (ask.challenge ? (!posted && get("code_challenge_method") !== "S256") || !/^[A-Za-z0-9_-]{43}$/.test(ask.challenge) : !who.secret) {
		return sorry(400, "This link isn't complete", "Your AI app has to support PKCE with S256.");
	}
	ask.name = who.name;
	ask.session = SESSION.test(get("session")) ? get("session") : sessionIn(q.get("resource"), origin);

	if (!posted) {
		const seen = ask.session ? await env.SESSIONS.getByName(ask.session).ask(ask) : {};
		return consent(ask, seen);
	}
	if (get("action") !== "allow") {
		if (ask.session && get("auth_id")) await env.SESSIONS.getByName(ask.session).drop(get("auth_id"));
		return leave(goBack(ask.redirect, { error: "access_denied", state: ask.state, iss: origin }));
	}
	const typed = get("typed_session");
	const session = ask.session || sessionIn(typed, origin);
	if (!(await within(env.LIMIT_WRONG, `${sender(request)} ${session}`))) return consent(ask, { status: 429, error: "Too many tries. Wait a minute.", typed });
	const code = session ? await env.SESSIONS.getByName(session).allow(ask, get("token").trim()) : null;
	if (!code) return consent(ask, { status: 403, error: "That link or token isn't right, or RushStudio isn't open with MCP on. Copy both again in RushStudio, in MCP, Connect.", typed });
	return leave(goBack(ask.redirect, { code, state: ask.state, iss: origin }));
}

async function token(request, env) {
	const bad = (error, why, status = 400) => json(request, status, { error, error_description: why });
	const raw = (await read(request, 16 * 1024)) || "";
	let q;
	try {
		q = (request.headers.get("Content-Type") || "").includes("application/json") ? new URLSearchParams(Object.entries(JSON.parse(raw)).map(([k, v]) => [k, String(v ?? "")])) : new URLSearchParams(raw);
	} catch {
		return bad("invalid_request", "The body can't be read");
	}
	let client = q.get("client_id") || "";
	let secret = q.get("client_secret") || "";
	const basic = /^Basic\s+(.+)$/i.exec(request.headers.get("Authorization") || "");
	if (basic) {
		try {
			const [id, ...rest] = atob(basic[1].trim()).split(":");
			client = decodeURIComponent(id);
			secret = decodeURIComponent(rest.join(":"));
		} catch {
			return bad("invalid_client", "The client can't be read", 401);
		}
	}
	const grant = q.get("grant_type");
	const given = q.get(grant === "refresh_token" ? "refresh_token" : "code") || "";
	if (grant !== "refresh_token" && grant !== "authorization_code") return bad("unsupported_grant_type", "Only authorization_code and refresh_token");
	const session = new RegExp(`^rs[or]_(${SID})\\.[0-9a-f]{48}$`).exec(given)?.[1];
	if (!session) return bad("invalid_grant", "Expired or not known");
	if (!(await within(env.LIMIT_WRONG, `${sender(request)} ${session}`))) return slow(request);
	if (client.startsWith("rsc_")) {
		const c = await env.CLIENTS.getByName(client).look();
		if (!c || (c.secret && !same(await hash(secret), c.secret))) return bad("invalid_client", "Client authentication failed", 401);
	}
	const made = await env.SESSIONS.getByName(session).trade(grant, given, { client, redirect: q.get("redirect_uri") || "", verifier: q.get("code_verifier") || "" });
	if (made.error) return bad("invalid_grant", made.error);
	return json(request, 200, { access_token: made.access, token_type: "Bearer", expires_in: ACCESS_LASTS / 1000, refresh_token: made.refresh, scope: "mcp:tools" });
}

// ── The front door ───────────────────────────────────────────────────────────

export default {
	async fetch(request, env) {
		const url = new URL(request.url);
		const origin = env.ORIGIN || url.origin;
		const path = url.pathname;
		const reading = request.method === "GET" || request.method === "HEAD";
		try {
			if (!(await within(env.LIMIT_ALL, sender(request)))) return slow(request);

			const line = LINE.exec(path);
			if (line) {
				if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") return new Response("This address is for RushStudio itself.", { status: 426 });
				// Only the app dials in. A web page always says where it comes from.
				if (request.headers.has("Origin") && request.headers.get("Origin") !== origin) return new Response("Not from a web page.", { status: 403 });
				if (!(await within(env.LIMIT_LINES, sender(request)))) return new Response("Too many connections", { status: 429 });
				return env.SESSIONS.getByName(line[1]).fetch(request);
			}

			if (request.method === "OPTIONS") return bare(request, 204);

			const call = CALLS.exec(path);
			if (call) {
				const answer = await env.SESSIONS.getByName(call[1]).fetch(request);
				if (answer.status !== 401) return answer;
				if (!(await within(env.LIMIT_WRONG, `${sender(request)} ${call[1]}`))) return slow(request);
				return json(request, 401, { error: "RushStudio MCP: a token is needed (Authorization: Bearer <token>, or OAuth 2.1)" }, { "WWW-Authenticate": `Bearer resource_metadata="${origin}/.well-known/oauth-protected-resource${path}"` });
			}

			if (reading) {
				const known = /^\/\.well-known\/oauth-protected-resource(\/mcp\/.+)?$/.exec(path) || new RegExp(`^(/mcp/${SID}(?:/mcp)?)/\\.well-known/oauth-protected-resource/?$`).exec(path);
				if (known && (!known[1] || CALLS.test(known[1]))) {
					return json(request, 200, { resource: `${origin}${known[1] || "/mcp"}`, authorization_servers: [origin], bearer_methods_supported: ["header"], scopes_supported: ["mcp:tools"], resource_name: "RushStudio" });
				}
				if (path === "/.well-known/oauth-authorization-server" || path === "/.well-known/openid-configuration") {
					return json(request, 200, {
						issuer: origin,
						authorization_endpoint: `${origin}/oauth/authorize`,
						token_endpoint: `${origin}/oauth/token`,
						registration_endpoint: `${origin}/oauth/register`,
						response_types_supported: ["code"],
						grant_types_supported: ["authorization_code", "refresh_token"],
						token_endpoint_auth_methods_supported: ["none", "client_secret_post", "client_secret_basic"],
						code_challenge_methods_supported: ["S256"],
						scopes_supported: ["mcp:tools"],
						authorization_response_iss_parameter_supported: true,
						client_id_metadata_document_supported: true,
					});
				}
				if (path === "/health") return json(request, 200, { ok: true });
				if (path === "/") return page(200, "<h1>RushStudio</h1><p>This is where AI apps reach a game you have open in RushStudio. In the app, open MCP and copy your own link.</p>");
				if (path === "/oauth/status") {
					const id = url.searchParams.get("auth_id") || "";
					const session = new RegExp(`^(${SID})\\.[0-9a-f]{32}$`).exec(id)?.[1];
					const seen = session ? await env.SESSIONS.getByName(session).decided(id) : null;
					if (!seen) return json(request, 404, { status: "expired" });
					if (seen.waiting) return json(request, 200, { status: "pending" });
					return json(request, 200, { status: seen.code ? "approved" : "denied", redirect: goBack(seen.redirect, { ...(seen.code ? { code: seen.code } : { error: "access_denied" }), state: seen.state, iss: origin }) });
				}
			}
			if (path === "/oauth/authorize" && (request.method === "GET" || request.method === "POST")) return await authorize(request, env, url, origin);
			if (request.method === "POST" && path === "/oauth/register") return await register(request, env);
			if (request.method === "POST" && path === "/oauth/token") return await token(request, env);
			return json(request, 404, { error: "not_found" });
		} catch (e) {
			console.error(path.split("/")[1], e?.name, e?.message);
			return json(request, 503, { error: "RushStudio's MCP link has a problem right now. Try again." });
		}
	},
};

// ── An AI app that registered itself ─────────────────────────────────────────

export class Client extends DurableObject {
	async keep(c) {
		await this.ctx.storage.put("c", c);
		await this.ctx.storage.setAlarm(Date.now() + CLIENT_LASTS);
	}
	async look() {
		const c = await this.ctx.storage.get("c");
		// Still in use: keep it, but don't write more than once a week.
		if (c && ((await this.ctx.storage.getAlarm()) || 0) < Date.now() + CLIENT_LASTS - 7 * 24 * 60 * MINUTE) await this.ctx.storage.setAlarm(Date.now() + CLIENT_LASTS);
		return c || null;
	}
	async alarm() {
		await this.ctx.storage.deleteAll();
	}
}

// ── One phone's session ──────────────────────────────────────────────────────
//
// Kept: "s" the hash of its token and whether one is needed; "g:<hash>" what
// was approved (an access or refresh token, or a code to trade for them);
// "p:<id>" questions waiting for an answer; "m:<id>" which AI apps called
// lately, by name.

export class Session extends DurableObject {
	constructor(ctx, env) {
		super(ctx, env);
		this.calls = new Map();
		this.waiting = [];
		// Answered without waking this object, so an idle phone costs nothing.
		ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair(PING, '{"type":"pong"}'));
	}

	async fetch(request) {
		if (request.headers.get("Upgrade")?.toLowerCase() === "websocket") return this.dial(request);
		return this.call(request);
	}

	/** The registered socket that still shows signs of life. */
	live() {
		for (const ws of this.ctx.getWebSockets()) {
			const a = ws.deserializeAttachment();
			if (!a?.on || ws.readyState !== 1) continue;
			const heard = Math.max(a.at, this.ctx.getWebSocketAutoResponseTimestamp(ws)?.getTime() || 0, this.heard || 0);
			if (Date.now() - heard < SILENT) return ws;
		}
		return null;
	}

	dial(request) {
		if (this.ctx.getWebSockets().length >= MOST_LINES) {
			// The oldest one that never registered, or that went silent, makes room.
			const live = this.live();
			const old = this.ctx.getWebSockets().find((ws) => ws !== live);
			old?.close(1008, "Replaced");
		}
		const [phone, here] = Object.values(new WebSocketPair());
		this.ctx.acceptWebSocket(here);
		here.serializeAttachment({ on: false, at: Date.now(), sid: LINE.exec(new URL(request.url).pathname)[1] });
		return new Response(null, { status: 101, webSocket: phone });
	}

	async webSocketMessage(ws, raw) {
		if (typeof raw !== "string") return;
		const a = ws.deserializeAttachment() || {};
		if (!a.on && raw.length > 64 * 1024) return ws.close(1009, "Too long");
		let m;
		try {
			m = JSON.parse(raw);
		} catch {
			return;
		}
		if (m?.type === "register") return this.registered(ws, a, m);
		if (!a.on) return void ws.send(JSON.stringify({ type: "error", message: "Register first" }));
		this.heard = Date.now();
		switch (m?.type) {
			case "ping":
				return void ws.send('{"type":"pong"}');
			case "response": {
				const c = this.calls.get(String(m.id));
				if (!c) return;
				if (raw.length > MOST_ANSWER) c.fail(new Error("The answer is too large to send. Ask for less at once."));
				else c.done({ response: m.response ?? null, initialized: m.initialized ?? null });
				return;
			}
			case "settings":
				return void (await this.settings(m));
			case "auth_decision": {
				const key = `p:${m.auth_id}`;
				const p = await this.ctx.storage.get(key);
				if (p) await this.ctx.storage.put(key, { ...p, decision: m.approved === true ? "yes" : "no" });
				return;
			}
			case "revoke_client":
			case "revoke_all": {
				const gone = [];
				for (const [k, g] of await this.ctx.storage.list({ prefix: "g:" })) if (m.type === "revoke_all" || g.client === m.client_id) gone.push(k);
				for (const [k, c] of await this.ctx.storage.list({ prefix: "m:" })) if (m.type === "revoke_all" || c.client === m.client_id) gone.push(k);
				await this.erase(gone);
				return this.tell();
			}
		}
	}

	async registered(ws, a, m) {
		const refuse = (message, code = 1008) => {
			ws.send(JSON.stringify({ type: "error", message }));
			ws.close(code, message.slice(0, 100));
		};
		if (m.session !== undefined && m.session !== a.sid) return refuse("Wrong session id");
		if (typeof m.token !== "string" || m.token.length < 16 || m.token.length > 256) return refuse("The token is too short");
		const s = await this.ctx.storage.get("s");
		const mine = await hash(m.token);
		// A session belongs to whoever holds its token, until it is forgotten.
		if (s && !same(mine, s.token)) return refuse("Session id is already in use");
		for (const other of this.ctx.getWebSockets()) {
			if (other === ws) continue;
			other.serializeAttachment({ ...other.deserializeAttachment(), on: false });
			other.close(1000, "Replaced by newer connection");
		}
		this.abandon("RushStudio reconnected while it worked on this. Try again.");
		ws.serializeAttachment({ ...a, on: true, at: Date.now() });
		await this.ctx.storage.put("s", { token: mine, need: m.require_token !== false });
		await this.ctx.storage.setAlarm(Date.now() + 60 * MINUTE);
		ws.send(JSON.stringify({ type: "registered", session: a.sid, mcp_url: `${this.env.ORIGIN}/mcp/${a.sid}` }));
		await this.tell();
		for (const go of this.waiting.splice(0)) go();
	}

	async settings(m) {
		const s = await this.ctx.storage.get("s");
		if (!s) return;
		const next = { ...s };
		if (typeof m.token === "string" && m.token.length >= 16 && m.token.length <= 256) next.token = await hash(m.token);
		if (typeof m.require_token === "boolean") next.need = m.require_token;
		if (next.token !== s.token || next.need !== s.need) await this.ctx.storage.put("s", next);
	}

	async webSocketClose(ws) {
		try {
			ws.close(1000); // say goodbye back, or the phone waits for it
		} catch {}
		await this.hungUp(ws);
	}
	async webSocketError(ws) {
		await this.hungUp(ws);
	}
	async hungUp(ws) {
		const a = ws.deserializeAttachment();
		if (!a?.on) return;
		ws.serializeAttachment({ ...a, on: false });
		this.abandon("RushStudio went away while it worked on this. On a phone, keep the app open.");
		if (await this.ctx.storage.get("s")) await this.ctx.storage.setAlarm(Date.now() + FORGET_AFTER);
	}
	abandon(why) {
		for (const c of [...this.calls.values()]) c.fail(new Error(why));
	}

	/** Forgets what ran out, and everything once nothing is left to come back to. */
	async alarm() {
		const now = Date.now();
		const gone = [];
		let last = 0;
		for (const [k, g] of await this.ctx.storage.list({ prefix: "g:" })) g.until > now ? (last = Math.max(last, g.until)) : gone.push(k);
		for (const [k, p] of await this.ctx.storage.list({ prefix: "p:" })) if (p.until <= now) gone.push(k);
		for (const [k, c] of await this.ctx.storage.list({ prefix: "m:" })) if (now - c.at > 24 * 60 * MINUTE) gone.push(k);
		await this.erase(gone);
		if (this.live()) return this.ctx.storage.setAlarm(now + 60 * MINUTE);
		for (const ws of this.ctx.getWebSockets()) ws.close(1001, "No sign of life");
		if (last) return this.ctx.storage.setAlarm(Math.min(last + 1000, now + 24 * 60 * MINUTE));
		await this.ctx.storage.deleteAll();
	}
	async erase(keys) {
		for (let i = 0; i < keys.length; i += 128) await this.ctx.storage.delete(keys.slice(i, i + 128));
	}

	/** Tells the phone who is connected, for its MCP panel. */
	async tell() {
		const ws = this.live();
		if (!ws) return;
		const now = Date.now();
		const clients = [...(await this.ctx.storage.list({ prefix: "m:" }))].filter(([, c]) => now - c.at < 10 * MINUTE).map(([k, c]) => ({ id: k.slice(2, 10), name: c.name, last_seen_ms: now - c.at }));
		const approved = new Map();
		for (const g of (await this.ctx.storage.list({ prefix: "g:" })).values()) if (g.kind !== "code" && g.until > now) approved.set(g.client, g.name);
		ws.send(JSON.stringify({ type: "clients", clients, oauth_clients: [...approved].map(([client_id, name]) => ({ client_id, name })) }));
	}

	// ── Approving ──

	/** An app asks in. The phone shows the question if it is on the line. */
	async ask(ask) {
		const ws = this.live();
		if (!ws || !(await this.ctx.storage.get("s"))) return {};
		const now = Date.now();
		const open = [...(await this.ctx.storage.list({ prefix: "p:" }))];
		await this.erase(open.filter(([, p]) => p.until <= now).map(([k]) => k));
		if (open.filter(([, p]) => p.until > now).length >= MOST_PENDING) return { error: "Too many apps are asking at once. Wait five minutes." };
		const id = `${ask.session}.${random(16)}`;
		await this.ctx.storage.put(`p:${id}`, { ...ask, until: now + APPROVAL_LASTS });
		ws.send(JSON.stringify({ type: "auth_request", auth_id: id, client_name: ask.name, client_id: ask.client }));
		return { online: true, id };
	}
	async drop(id) {
		await this.ctx.storage.delete(`p:${id}`);
	}
	/** What the phone answered. A yes is handed out once, as a code. */
	async decided(id) {
		const p = await this.ctx.storage.get(`p:${id}`);
		if (!p || p.until < Date.now()) return null;
		if (!p.decision) return { waiting: true };
		await this.ctx.storage.delete(`p:${id}`);
		return { redirect: p.redirect, state: p.state, code: p.decision === "yes" ? await this.code(p) : null };
	}
	/** The person typed the token on the page instead. */
	async allow(ask, given) {
		const s = await this.ctx.storage.get("s");
		if (!s || !given || !same(await hash(given), s.token)) return null;
		return this.code(ask);
	}
	async grant(kind, letters, lasts, g) {
		const value = `${letters}${random(24)}`;
		await this.ctx.storage.put(`g:${await hash(value)}`, { ...g, kind, until: Date.now() + lasts });
		return value;
	}
	async code(ask) {
		return this.grant("code", `rso_${this.sid(ask.session)}.`, APPROVAL_LASTS, { client: ask.client, name: ask.name, redirect: ask.redirect, challenge: ask.challenge });
	}
	sid(known) {
		return known || this.ctx.id.name;
	}

	/** A code, or a refresh token, for a fresh access token. */
	async trade(grant, given, { client, redirect, verifier }) {
		const key = `g:${await hash(given)}`;
		const g = await this.ctx.storage.get(key);
		const wanted = grant === "refresh_token" ? "refresh" : "code";
		if (!g || g.kind !== wanted || g.until < Date.now()) return { error: "Expired or not known" };
		if (g.kind === "code") await this.ctx.storage.delete(key); // works once, right or wrong
		if (client !== g.client) return { error: "Given to another app" };
		const to = { client: g.client, name: g.name };
		if (g.kind === "code") {
			if (redirect && redirect !== g.redirect) return { error: "redirect_uri mismatch" };
			if (g.challenge && !same(base64url(await digest(verifier)), g.challenge)) return { error: "PKCE verification failed" };
			await this.room();
			const refresh = await this.grant("refresh", `rsr_${given.slice(4, given.lastIndexOf("."))}.`, REFRESH_LASTS, to);
			const access = await this.grant("access", "rsa_", ACCESS_LASTS, to);
			await this.tell();
			return { access, refresh };
		}
		await this.room();
		await this.ctx.storage.put(key, { ...g, until: Date.now() + REFRESH_LASTS });
		return { access: await this.grant("access", "rsa_", ACCESS_LASTS, to), refresh: given };
	}
	/** Clears what ran out; past the limit, the ones that run out first go. */
	async room() {
		const all = [...(await this.ctx.storage.list({ prefix: "g:" }))].sort((a, b) => a[1].until - b[1].until);
		const now = Date.now();
		const gone = all.filter(([, g]) => g.until <= now).map(([k]) => k);
		for (const kind of ["access", "refresh"]) {
			const some = all.filter(([, g]) => g.kind === kind && g.until > now);
			gone.push(...some.slice(0, Math.max(0, some.length - MOST_GRANTS + 1)).map(([k]) => k));
		}
		await this.erase(gone);
	}

	// ── Calls ──

	async who(request) {
		const s = await this.ctx.storage.get("s");
		if (!s) return null;
		const given = (request.headers.get("Authorization") || "").replace(/^Bearer\s+/i, "").trim();
		if (given) {
			const h = await hash(given);
			if (same(h, s.token)) return { name: "AI app", client: "" };
			const g = await this.ctx.storage.get(`g:${h}`);
			if (g?.kind === "access" && g.until > Date.now()) return { name: g.name, client: g.client };
		}
		return s.need ? null : { name: "AI app", client: "" };
	}

	async call(request) {
		const who = await this.who(request);
		if (!who) return new Response(null, { status: 401 });
		if (request.method === "HEAD") return bare(request, 200);
		const mcp = request.headers.get("Mcp-Session-Id") || "";
		const key = /^[0-9a-f]{32}$/.test(mcp) ? `m:${mcp}` : "";
		if (request.method === "DELETE") {
			if (key && (await this.ctx.storage.delete(key))) await this.tell();
			return bare(request, 200);
		}
		if (request.method !== "POST") return bare(request, 405, { Allow: "POST, DELETE, OPTIONS, HEAD" });

		let msg;
		try {
			const text = await read(request, MOST_BODY);
			if (text === null) return json(request, 413, { jsonrpc: "2.0", id: null, error: { code: -32600, message: "The call is too large" } });
			msg = JSON.parse(text);
		} catch {}
		if (!msg || typeof msg !== "object" || Array.isArray(msg)) return json(request, 400, { jsonrpc: "2.0", id: null, error: { code: -32700, message: "Send one JSON-RPC message" } });
		let name = who.name;
		if (key) {
			const c = await this.ctx.storage.get(key);
			if (c) {
				name = c.name;
				if (Date.now() - c.at > 2 * MINUTE) await this.ctx.storage.put(key, { ...c, at: Date.now() });
			}
		}
		// A notification or an answer: nothing to wait for.
		if (msg.id === undefined || msg.id === null || typeof msg.method !== "string") return bare(request, 202);
		if (this.calls.size >= MOST_CALLS) return slow(request);

		const tool = msg.method === "tools/call";
		const failed = (e) =>
			tool
				? { jsonrpc: "2.0", id: msg.id, result: { content: [{ type: "text", text: e.message }], isError: true } }
				: { jsonrpc: "2.0", id: msg.id, error: { code: -32000, message: e.message } };
		const answer = this.send(msg, name).then(
			(r) => r,
			(e) => ({ response: failed(e) }),
		);
		const first = tool && (request.headers.get("Accept") || "").includes("text/event-stream") ? await Promise.race([answer, after(STREAM_AFTER)]) : await answer;
		if (!first) {
			// Slow tool: say "still here" now and then, so nothing on the way hangs up.
			const { readable, writable } = new TransformStream();
			const out = writable.getWriter();
			const put = (s) => out.write(new TextEncoder().encode(s));
			const run = async () => {
				let beat;
				try {
					const beating = () => put(": still working\n\n").catch(() => clearInterval(beat));
					await beating();
					beat = setInterval(beating, STREAM_BEAT);
					const r = await answer;
					clearInterval(beat);
					if (r.response) await put(`event: message\ndata: ${JSON.stringify(r.response)}\n\n`);
					await out.close();
				} catch {
					clearInterval(beat);
				}
			};
			this.ctx.waitUntil(run());
			return new Response(readable, { headers: { "Content-Type": "text/event-stream; charset=utf-8", "Cache-Control": "no-store, no-transform", ...cors(request) } });
		}
		const more = {};
		if (first.initialized) {
			const id = random(16);
			const known = [...(await this.ctx.storage.list({ prefix: "m:" }))].sort((a, b) => a[1].at - b[1].at);
			await this.erase(known.slice(0, Math.max(0, known.length - 49)).map(([k]) => k));
			// With OAuth the approved name stands; it says where the app really is.
			await this.ctx.storage.put(`m:${id}`, { name: who.client ? who.name : String(first.initialized).slice(0, 80), client: who.client, at: Date.now() });
			more["Mcp-Session-Id"] = id;
			const version = first.response?.result?.protocolVersion;
			if (typeof version === "string") more["Mcp-Protocol-Version"] = version;
			await this.tell();
		}
		return first.response ? json(request, 200, first.response, more) : bare(request, 202, more);
	}

	async send(message, client) {
		let ws = this.live();
		if (!ws) {
			await Promise.race([new Promise((go) => this.waiting.push(go)), after(COMES_BACK)]);
			ws = this.live();
		}
		if (!ws) throw new Error("RushStudio isn't connected. Open RushStudio, open a game, and check that MCP is on. On a phone, keep the app on the screen.");
		const id = random(12);
		return new Promise((done, fail) => {
			const end = (f) => (v) => {
				clearTimeout(timer);
				this.calls.delete(id);
				f(v);
			};
			const timer = setTimeout(() => this.calls.get(id)?.fail(new Error("RushStudio didn't answer in ten minutes.")), CALL_LASTS);
			this.calls.set(id, { done: end(done), fail: end(fail) });
			try {
				ws.send(JSON.stringify({ type: "request", id, client, message }));
			} catch {
				this.calls.get(id)?.fail(new Error("RushStudio just disconnected. Try again."));
			}
		});
	}
}
