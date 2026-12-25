# Web build

The code can also be built for a browser (`crates/rustudio-web`, `web/`,
`scripts/serve-web.mjs`). RushStudio doesn't offer or test that build; it came
with Rustudio and is kept so that upstream changes still merge. For how it is
built and hosted, see the
[upstream project](https://github.com/rustudio-org/rustudio).

MCP from other devices, which upstream serves from its web server, runs on
RushStudio's own small service instead: [`tools/rush/mcp`](../tools/rush/mcp).
