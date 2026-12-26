# outbreaks-mcp

**TL;DR for humans:** an [MCP](https://modelcontextprotocol.io) server that lets an AI
assistant look up disease outbreak data (reported cases and deaths from WHO, CDC, ECDC and
WOAH) through the outbreaks API. All you need is the API's URL: no registration, no
token. Install with
`cargo install --locked --git https://github.com/jonperron/outbreaks-mcp`, then add it
to your client (below).

## Tools

All tools are read-only and return the API's JSON as text. Errors (bad dates, API
4xx/5xx, missing configuration) come back as tool errors that say how to fix the call.

| Tool | Summary | Parameters |
|------|---------|------------|
| `outbreaks_list_diseases` | List the diseases that have outbreak surveillance data. Start here. | none |
| `outbreaks_list_countries` | List the countries that have data for one disease. | `disease` (id from `outbreaks_list_diseases`, e.g. `mpox`) |
| `outbreaks_get_measures` | Get reported case and death counts for one disease over a date range, per country. Reporting frequency varies by disease and source. | `disease`; `since`, `until` (inclusive, `YYYY-MM-DD`); `country` (optional, e.g. `France`) |

The API is rate-limited: keep date ranges narrow and filter by country.

## Configuration

The host (your MCP client, Docker or Glama) supplies the API URL as an environment
variable, never as a tool argument. The API needs no credentials.

| Variable | Required | Description |
|----------|----------|-------------|
| `OUTBREAKS_API_URL` | yes | API base URL, e.g. `http://localhost:3001` |

The server starts and lists its tools without it (so registries can introspect it),
but tool calls fail with an error naming the missing variable.

Earlier versions also needed `OUTBREAKS_APP_ID` and `OUTBREAKS_TOKEN`. They are now
ignored, so you can remove them from existing configs.

## Client setup

The server speaks MCP over stdio, so any MCP client can launch it. The snippets use
`outbreaks-mcp` from `cargo install` (on `PATH`); use an absolute path or the Docker
command otherwise.

### Claude Code

```bash
claude mcp add outbreaks \
  -e OUTBREAKS_API_URL=http://localhost:3001 \
  -- outbreaks-mcp
```

### Claude Desktop, Cursor, Windsurf and other `mcpServers` clients

In `claude_desktop_config.json`, `~/.cursor/mcp.json`,
`~/.codeium/windsurf/mcp_config.json` or your client's equivalent:

```json
{
  "mcpServers": {
    "outbreaks": {
      "command": "outbreaks-mcp",
      "env": {
        "OUTBREAKS_API_URL": "http://localhost:3001"
      }
    }
  }
}
```

### VS Code

In `.vscode/mcp.json`:

```json
{
  "servers": {
    "outbreaks": {
      "type": "stdio",
      "command": "outbreaks-mcp",
      "env": {
        "OUTBREAKS_API_URL": "http://localhost:3001"
      }
    }
  }
}
```

## Docker

```bash
docker build -t outbreaks-mcp .
docker run -i --rm \
  -e OUTBREAKS_API_URL=... \
  outbreaks-mcp
```

`-i` is required: the container talks MCP on stdin/stdout. In a client config, use
`"command": "docker"` with these as `args`. From a container, `localhost` is the
container itself; use a reachable host (e.g. `host.docker.internal`) for a local API.

Released images are published to `ghcr.io/jonperron/outbreaks-mcp` (tags `X.Y.Z` and `X.Y`),
so `docker pull ghcr.io/jonperron/outbreaks-mcp` works without building.

## Glama

The repository is set up for [Glama](https://glama.ai) (`glama.json`, `Dockerfile`).
Glama runs the stdio server and exposes it over Streamable HTTP. Set
`OUTBREAKS_API_URL` in the Glama deployment's environment. A hosted server needs a
publicly reachable outbreaks API URL, not `localhost`.

## Development

```bash
cargo build --release   # binary: target/release/outbreaks-mcp
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

MIT, see [LICENSE](LICENSE).
