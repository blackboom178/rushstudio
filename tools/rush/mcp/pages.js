// The public address, rushstudio-mcp.pages.dev. Everything happens in the
// Worker behind it (worker.js), which has no address of its own.
export default {
	fetch: (request, env) => env.RELAY.fetch(request),
};
