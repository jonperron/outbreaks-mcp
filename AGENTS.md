# AGENTS.md

Stdio MCP server (Rust, `rmcp`) wrapping the outbreaks API. All code is in
`src/main.rs`: the `Outbreaks` server, its three read-only tools, and tests
against a `wiremock` mock API.

## Rules

- stdout is the MCP channel: never print to it. Diagnostics go to stderr.
- Never log or display `OUTBREAKS_TOKEN`; do not derive `Debug` on `Outbreaks`.
- Tools stay read-only; registration is not a tool.
- API failures are tool errors (`CallToolResult::error`), never panics.

## Commands

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Definition of done

- All four commands above pass.
- Smoke test: pipe `initialize`, `notifications/initialized` and `tools/list`
  JSON-RPC lines into the binary (dummy env vars are fine) and see the three tools.
- README updated if tools, env vars or setup changed.

<!-- OPENWIKI:START -->

## OpenWiki

This repository has a generated `openwiki/` evidence index. It is optional just-in-time context, not required startup reading.

- Treat source code and tests as authoritative. A brief's unknowns and review items are verification gaps, not automatic requirements.
- Prefer the narrowest quiet validation that proves the changed behavior. Preserve complete failure output.

The scheduled OpenWiki GitHub Actions workflow refreshes the repository wiki. Do not hand-edit generated OpenWiki pages unless explicitly asked; prefer updating source code/docs and letting OpenWiki regenerate.

<!-- OPENWIKI:END -->
