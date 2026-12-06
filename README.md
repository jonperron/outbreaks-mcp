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

All three environment variables are required; the server exits at startup if one is
missing.

| Variable | Value |
|----------|-------|
| `OUTBREAKS_API_URL` | API base URL, e.g. `http://localhost:3001` (local default) |
| `OUTBREAKS_APP_ID` | `app_id` from registration (sent as `X-App-Id`) |
| `OUTBREAKS_TOKEN` | `obk_...` token from registration (sent as `Authorization: Bearer`) |

## Claude Code

```bash
claude mcp add outbreaks \
  -e OUTBREAKS_API_URL=http://localhost:3001 \
  -e OUTBREAKS_APP_ID=<uuid> \
  -e OUTBREAKS_TOKEN=obk_... \
  -- /path/to/outbreaks-mcp/target/release/outbreaks-mcp
```

## Claude Desktop

In `claude_desktop_config.json`:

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

## License

MIT, see [LICENSE](LICENSE).
