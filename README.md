# outbreaks-mcp

**TL;DR for humans:** an [MCP](https://modelcontextprotocol.io) server that lets an AI
assistant look up disease outbreak data (daily cases and deaths from WHO, CDC, ECDC and
WOAH) through the outbreaks API. You need an outbreaks API URL plus an app id and token
from it. Install with
`cargo install --locked --git https://github.com/jonperron/outbreaks-mcp`, then add it
to your client (below).

## Tools

All tools are read-only and return the API's JSON as text. Errors (bad dates, API
4xx/5xx, missing configuration) come back as tool errors that say how to fix the call.

| Tool | Summary | Parameters |
|------|---------|------------|
| `outbreaks_list_diseases` | List the diseases that have outbreak surveillance data. Start here. | none |
| `outbreaks_list_countries` | List the countries that have data for one disease. | `disease` (id from `outbreaks_list_diseases`, e.g. `mpox`) |
| `outbreaks_get_measures` | Get daily case and death counts for one disease over a date range, per country. | `disease`; `since`, `until` (inclusive, `YYYY-MM-DD`); `country` (optional, e.g. `France`) |

The API is rate-limited: keep date ranges narrow and filter by country.

## Configuration

The host (your MCP client, Docker or Glama) supplies credentials as environment
variables; they are never tool arguments and the token is never logged.

| Variable | Required | Description |
|----------|----------|-------------|
| `OUTBREAKS_API_URL` | yes | API base URL, e.g. `http://localhost:3001` |
| `OUTBREAKS_APP_ID` | yes | `app_id` from registration (sent as `X-App-Id`) |
| `OUTBREAKS_TOKEN` | yes | `obk_...` token from registration (sent as `Authorization: Bearer`) |

The server starts and lists its tools without them (so registries can introspect it),
but tool calls fail with an error naming the missing variables.

Register once to get credentials. The token cannot be recovered, so store it safely:

```bash
curl -X POST "$OUTBREAKS_API_URL/api/register" \
  -H 'Content-Type: application/json' \
  -d '{"name": "my-mcp-client", "description": "Personal MCP access"}'
# => {"app_id": "<uuid>", "token": "obk_..."}
```

## Client setup

The server speaks MCP over stdio, so any MCP client can launch it. The snippets use
`outbreaks-mcp` from `cargo install` (on `PATH`); use an absolute path or the Docker
command otherwise.

### Claude Code

```bash
claude mcp add outbreaks \
  -e OUTBREAKS_API_URL=http://localhost:3001 \
  -e OUTBREAKS_APP_ID=<uuid> \
  -e OUTBREAKS_TOKEN=obk_... \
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
        "OUTBREAKS_API_URL": "http://localhost:3001",
        "OUTBREAKS_APP_ID": "<uuid>",
        "OUTBREAKS_TOKEN": "obk_..."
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
        "OUTBREAKS_API_URL": "http://localhost:3001",
        "OUTBREAKS_APP_ID": "<uuid>",
        "OUTBREAKS_TOKEN": "obk_..."
      }
    }
  }
}
```

## Docker

```bash
docker build -t outbreaks-mcp .
docker run -i --rm \
  -e OUTBREAKS_API_URL=... -e OUTBREAKS_APP_ID=... -e OUTBREAKS_TOKEN=... \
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
`OUTBREAKS_API_URL`, `OUTBREAKS_APP_ID` and `OUTBREAKS_TOKEN` in the Glama
deployment's environment; Glama encrypts them at rest. A hosted server needs a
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
