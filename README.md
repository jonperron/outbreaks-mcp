# outbreaks-mcp

A stdio [MCP](https://modelcontextprotocol.io) server that is a thin client over the
outbreaks API (disease surveillance data from WHO, CDC, ECDC and WOAH). It exposes
three read-only tools and returns the API's JSON as text:

| Tool | API call |
|------|----------|
| `list_diseases()` | `GET /api/measures/diseases` |
| `list_countries(disease)` | `GET /api/measures/countries?disease=` |
| `get_measures(disease, since, until, country?)` | `GET /api/measures?...` (dates ISO 8601, inclusive) |

API errors (4xx/5xx) come back as MCP tool errors with the HTTP status and the API's
message. The API is rate-limited; keep date ranges narrow.

## Register once

Credentials are issued once and the token cannot be recovered, so store it safely:

```bash
curl -X POST "$OUTBREAKS_API_URL/api/register" \
  -H 'Content-Type: application/json' \
  -d '{"name": "my-mcp-client", "description": "Personal MCP access"}'
# => {"app_id": "<uuid>", "token": "obk_..."}
```

## Build

```bash
cargo build --release   # binary: target/release/outbreaks-mcp
```

## Configuration

| Variable | Value |
|----------|-------|
| `OUTBREAKS_API_URL` | API base URL, e.g. `http://localhost:3001` (local default) |
| `OUTBREAKS_APP_ID` | `app_id` from registration (sent as `X-App-Id`) |
| `OUTBREAKS_TOKEN` | `obk_...` token from registration (sent as `Authorization: Bearer`) |

The server starts and lists its tools without them (so registries can introspect
it), but every tool call returns an error naming the missing variables until all
three are set. The token is never logged.

## Client setup

The server speaks MCP over stdio, so any MCP client can launch it. Replace the
binary path with your build (or use the Docker command below).

### Claude Code

```bash
claude mcp add outbreaks \
  -e OUTBREAKS_API_URL=http://localhost:3001 \
  -e OUTBREAKS_APP_ID=<uuid> \
  -e OUTBREAKS_TOKEN=obk_... \
  -- /path/to/outbreaks-mcp/target/release/outbreaks-mcp
```

### Claude Desktop, Cursor, Windsurf and other `mcpServers` clients

In `claude_desktop_config.json`, `~/.cursor/mcp.json`,
`~/.codeium/windsurf/mcp_config.json` or your client's equivalent:

```json
{
  "mcpServers": {
    "outbreaks": {
      "command": "/path/to/outbreaks-mcp/target/release/outbreaks-mcp",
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
      "command": "/path/to/outbreaks-mcp/target/release/outbreaks-mcp",
      "env": {
        "OUTBREAKS_API_URL": "http://localhost:3001",
        "OUTBREAKS_APP_ID": "<uuid>",
        "OUTBREAKS_TOKEN": "obk_..."
      }
    }
  }
}
```

### Docker

```bash
docker build -t outbreaks-mcp .
docker run -i --rm \
  -e OUTBREAKS_API_URL=... -e OUTBREAKS_APP_ID=... -e OUTBREAKS_TOKEN=... \
  outbreaks-mcp
```

`-i` is required: the container talks MCP on stdin/stdout. In a client config, use
`"command": "docker"` with these as `args`. From a container, `localhost` is the
container itself; use a reachable host (e.g. `host.docker.internal`) for a local API.

### Glama

The repository is set up for [Glama](https://glama.ai) (`glama.json`, `Dockerfile`).
Glama runs the stdio server and exposes it over Streamable HTTP. Set
`OUTBREAKS_API_URL`, `OUTBREAKS_APP_ID` and `OUTBREAKS_TOKEN` in the Glama
deployment's environment; Glama encrypts them at rest. A hosted server needs a
publicly reachable outbreaks API URL, not `localhost`.

## License

MIT, see [LICENSE](LICENSE).
