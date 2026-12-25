# The way in for AI apps

RushStudio can be driven by Claude and other AI apps through MCP. On a phone the
app has no address of its own, so it dials out to this service and stays on the
line. The AI app calls `https://rushstudio-mcp.pages.dev/mcp/<session>`, and the
service passes the call down that line and the answer back.

```
AI app ── POST /mcp/<session> ──▶ pages.js ──▶ worker.js ◀── wss /ws/<session> ── phone
                                              one Durable Object per session
```

It was rewritten for Cloudflare from `scripts/mcp-relay.mjs` (© the Rustudio
contributors, GPL-3.0-only).

## Who gets in

- The session is 16 random hex digits and the token 32, both made on the phone.
  Without the token the answer is the same whether a session exists or not.
- An AI app that can't be given a token by hand uses OAuth 2.1 with PKCE: a page
  asks "Let Claude (claude.ai) into RushStudio?", and the person taps Approve on
  the phone, or types the token on the page. The name always comes with the
  address the app returns to, because anyone can call themselves Claude.
- Access lasts an hour and is renewed for 30 days. The MCP panel in the app
  lists who was allowed in and takes it back.
- Another phone can't take over a session without its token, and a web page
  can't open a phone's line.
- Limits: 600 requests a minute from one sender, 20 wrong tokens, 16 calls at
  once in one session, 8 MB a call, 24 MB an answer.

## What it keeps

Hashes of the token and of what was approved, the approved app's name, and when
an AI app last called. No tool calls, no games, no addresses. A session is
forgotten 15 minutes after the phone hangs up, or when its last approval ends.

## Run it

It fits Cloudflare's free plan: an idle phone sleeps and costs nothing. Past the
plan's daily requests it answers with errors until the next day; it never bills.

```sh
NODE_MODULES=<folder with wrangler and @modelcontextprotocol/sdk> node --test test.mjs
LIVE=https://rushstudio-mcp.pages.dev … node --test test.mjs     # the real one

wrangler deploy                                                  # worker.js, the logic
mkdir -p /tmp/site && cp pages.js /tmp/site/_worker.js
wrangler pages deploy /tmp/site --project-name rushstudio-mcp    # the address
```

The Pages project needs one service binding, `RELAY`, to the Worker
`rushstudio-mcp`. To run your own copy, change `ORIGIN` in `wrangler.jsonc` and
`branding::MCP_ORIGIN` in the app.
