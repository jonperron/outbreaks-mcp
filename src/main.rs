use std::time::Duration;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, ContentBlock},
    schemars, tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;

/// Thin MCP client over the outbreaks API. No `Debug`: it holds the token.
#[derive(Clone)]
struct Outbreaks {
    http: reqwest::Client,
    base_url: String,
    app_id: String,
    token: String,
    tool_router: ToolRouter<Self>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct CountriesArgs {
    /// Disease id, exactly as returned by list_diseases.
    disease: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct MeasuresArgs {
    /// Disease id, exactly as returned by list_diseases.
    disease: String,
    /// Inclusive start date, ISO 8601 (e.g. 2024-01-01).
    since: String,
    /// Inclusive end date, ISO 8601 (e.g. 2024-01-31).
    until: String,
    /// Optional country name, exact case-insensitive match on a name from list_countries.
    country: Option<String>,
}

#[tool_router]
impl Outbreaks {
    fn new(base_url: &str, app_id: String, token: String) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(60))
                .build()
                .expect("HTTP client builds"),
            base_url: base_url.trim_end_matches('/').to_owned(),
            app_id,
            token,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "List diseases with surveillance data (WHO, CDC, ECDC, WOAH): id, group, \
                       affected population, sources and first/last observation dates. Call this \
                       first to get valid disease ids for the other tools.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn list_diseases(&self) -> CallToolResult {
        self.get("/api/measures/diseases", &[]).await
    }

    #[tool(
        description = "List country names that have data for a disease. Use list_diseases first \
                       for a valid disease id.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn list_countries(&self, Parameters(args): Parameters<CountriesArgs>) -> CallToolResult {
        self.get("/api/measures/countries", &[("disease", &args.disease)])
            .await
    }

    #[tool(
        description = "Daily new/total case and death counts for one disease between two dates, \
                       per country (or one country). Use list_diseases first for a valid disease \
                       id and its date coverage. Keep date ranges narrow and filter by country \
                       when possible: responses can be very large.",
        annotations(read_only_hint = true, open_world_hint = true)
    )]
    async fn get_measures(&self, Parameters(args): Parameters<MeasuresArgs>) -> CallToolResult {
        let mut query = vec![
            ("disease", args.disease.as_str()),
            ("since", args.since.as_str()),
            ("until", args.until.as_str()),
        ];
        if let Some(country) = &args.country {
            query.push(("country", country));
        }
        self.get("/api/measures", &query).await
    }
}

impl Outbreaks {
    /// GETs `path` and maps the outcome to a tool result: the JSON body as text on
    /// success, a tool error carrying the status and API message otherwise.
    async fn get(&self, path: &str, query: &[(&str, &str)]) -> CallToolResult {
        let response = self
            .http
            .get(format!("{}{path}", self.base_url))
            .header("X-App-Id", &self.app_id)
            .bearer_auth(&self.token)
            .query(query)
            .send()
            .await;
        let response = match response {
            Ok(response) => response,
            Err(e) => return tool_error(format!("request to outbreaks API failed: {e}")),
        };
        let status = response.status();
        let body = match response.text().await {
            Ok(body) => body,
            Err(e) => return tool_error(format!("reading outbreaks API response failed: {e}")),
        };
        if status.is_success() {
            return CallToolResult::success(vec![ContentBlock::text(body)]);
        }
        let message = serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_owned))
            .unwrap_or(body);
        let hint = if status == reqwest::StatusCode::UNAUTHORIZED {
            " (check OUTBREAKS_APP_ID and OUTBREAKS_TOKEN)"
        } else {
            ""
        };
        tool_error(format!("outbreaks API returned {status}: {message}{hint}"))
    }
}

fn tool_error(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

#[tool_handler(router = self.tool_router, name = "outbreaks-mcp")]
impl ServerHandler for Outbreaks {}

fn env(name: &str) -> String {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("outbreaks-mcp: missing required environment variable {name}");
            std::process::exit(1);
        }
    }
}

#[tokio::main]
async fn main() {
    let server = Outbreaks::new(
        &env("OUTBREAKS_API_URL"),
        env("OUTBREAKS_APP_ID"),
        env("OUTBREAKS_TOKEN"),
    );
    // stdout is the MCP channel: diagnostics go to stderr only.
    let result = match server.serve(stdio()).await {
        Ok(service) => service.waiting().await.map(drop).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    if let Err(e) = result {
        eprintln!("outbreaks-mcp: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{header, method, path, query_param},
    };

    use super::*;

    fn text(result: &CallToolResult) -> &str {
        result.content[0]
            .as_text()
            .expect("text content")
            .text
            .as_str()
    }

    #[tokio::test]
    async fn get_measures_sends_auth_and_query() {
        let api = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/measures"))
            .and(header("X-App-Id", "app-1"))
            .and(header("Authorization", "Bearer obk_test"))
            .and(query_param("disease", "mpox"))
            .and(query_param("since", "2024-01-01"))
            .and(query_param("until", "2024-01-31"))
            .and(query_param("country", "France"))
            .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"items":[]}"#))
            .expect(1)
            .mount(&api)
            .await;
        let server = Outbreaks::new(&api.uri(), "app-1".into(), "obk_test".into());

        let result = server
            .get_measures(Parameters(MeasuresArgs {
                disease: "mpox".into(),
                since: "2024-01-01".into(),
                until: "2024-01-31".into(),
                country: Some("France".into()),
            }))
            .await;

        assert_eq!(result.is_error, Some(false));
        assert_eq!(text(&result), r#"{"items":[]}"#);
    }

    #[tokio::test]
    async fn unauthorized_becomes_tool_error_with_hint() {
        let api = MockServer::start().await;
        Mock::given(path("/api/measures/diseases"))
            .respond_with(
                ResponseTemplate::new(401).set_body_string(r#"{"error":"invalid credentials"}"#),
            )
            .mount(&api)
            .await;
        let server = Outbreaks::new(&api.uri(), "app-1".into(), "obk_bad".into());

        let result = server.list_diseases().await;

        assert_eq!(result.is_error, Some(true));
        let message = text(&result);
        assert!(message.contains("401"), "{message}");
        assert!(message.contains("invalid credentials"), "{message}");
        assert!(message.contains("OUTBREAKS_TOKEN"), "{message}");
    }
}
