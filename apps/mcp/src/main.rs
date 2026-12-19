use std::{env, error::Error, time::Duration};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{
    Client, Method, StatusCode, Url,
    header::{AUTHORIZATION, HeaderValue},
    redirect::Policy,
};
use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router, transport,
};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};

struct QuoteTools {
    client: Client,
    api_url: Url,
    authorization: Option<HeaderValue>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Lookup {
    reference: String,
}

#[derive(Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct NewQuote {
    quote: String,
    author: String,
    notes: Option<String>,
    category: Option<String>,
}

#[derive(Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct QuoteChanges {
    #[serde(skip_serializing)]
    reference: String,
    #[serde(
        default,
        deserialize_with = "present_text",
        skip_serializing_if = "Option::is_none"
    )]
    quote: Option<String>,
    #[serde(
        default,
        deserialize_with = "present_text",
        skip_serializing_if = "Option::is_none"
    )]
    author: Option<String>,
    #[serde(
        default,
        deserialize_with = "present_value",
        skip_serializing_if = "Option::is_none"
    )]
    notes: Option<Option<String>>,
    #[serde(
        default,
        deserialize_with = "present_value",
        skip_serializing_if = "Option::is_none"
    )]
    category: Option<Option<String>>,
}

fn present_text<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

fn present_value<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(deserializer).map(Some)
}

struct Reply {
    body: Value,
    reference: Option<String>,
}

impl Reply {
    fn quote(self) -> CallToolResult {
        match self.reference {
            Some(reference) => {
                CallToolResult::structured(json!({ "reference": reference, "quote": self.body }))
            }
            None => tool_error("The API response is missing the quote reference."),
        }
    }
}

fn tool_error(message: &str) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

fn valid_reference(reference: &str) -> bool {
    !reference.is_empty()
        && reference
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn quote_reference(record: &Value) -> Option<String> {
    let quote = record.get("quote")?.as_str()?;
    let author = record.get("author")?.as_str()?;
    let key = serde_json::to_vec(&[quote, author]).ok()?;
    Some(URL_SAFE_NO_PAD.encode(key))
}

fn response_error(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => {
            "The API rejected the quote fields or reference."
        }
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => "The quote edit was denied.",
        StatusCode::NOT_FOUND => "No matching quote exists.",
        StatusCode::CONFLICT => "A quote with the same text and author already exists.",
        StatusCode::PAYLOAD_TOO_LARGE => "The quote request exceeds the API size limit.",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "The API did not accept the request format.",
        _ => "The Kuotes API could not complete this request.",
    }
}

impl QuoteTools {
    fn setup() -> Result<Self, Box<dyn Error>> {
        let address =
            env::var("KUOTES_API_URL").unwrap_or_else(|_| "http://127.0.0.1:3000".to_owned());
        let api_url = Url::parse(&address).map_err(|_| "KUOTES_API_URL is invalid")?;
        if !matches!(api_url.scheme(), "http" | "https")
            || api_url.host_str().is_none()
            || !api_url.username().is_empty()
            || api_url.password().is_some()
            || api_url.query().is_some()
            || api_url.fragment().is_some()
        {
            return Err("KUOTES_API_URL must be an HTTP(S) base URL without credentials".into());
        }

        let authorization = env::var("KUOTES_EDIT_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty())
            .map(|token| {
                let mut header = HeaderValue::from_str(&format!("Bearer {token}"))
                    .map_err(|_| "KUOTES_EDIT_TOKEN is invalid")?;
                header.set_sensitive(true);
                Ok::<_, &'static str>(header)
            })
            .transpose()?;

        Ok(Self {
            client: Client::builder()
                .redirect(Policy::none())
                .timeout(Duration::from_secs(15))
                .build()?,
            api_url,
            authorization,
        })
    }

    async fn request(
        &self,
        method: Method,
        suffix: Option<&str>,
        body: Option<Value>,
    ) -> Result<Reply, &'static str> {
        let mut url = self.api_url.clone();
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|()| "The Kuotes API URL is invalid.")?;
            path.pop_if_empty().push("quotes");
            if let Some(suffix) = suffix {
                path.push(suffix);
            }
        }

        let requires_token = method != Method::GET;
        let mut request = self.client.request(method, url);
        if requires_token {
            let authorization = self
                .authorization
                .clone()
                .ok_or("Quote editing requires KUOTES_EDIT_TOKEN in the MCP server environment.")?;
            request = request.header(AUTHORIZATION, authorization);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request
            .send()
            .await
            .map_err(|_| "Could not reach the Kuotes API.")?;
        if !response.status().is_success() {
            return Err(response_error(response.status()));
        }
        let reference = response
            .headers()
            .get("X-Quote-Reference")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = response
            .json()
            .await
            .map_err(|_| "The Kuotes API returned an unreadable response.")?;
        Ok(Reply { body, reference })
    }
}

#[tool_router]
impl QuoteTools {
    #[tool(description = "Get a random quote with its lookup reference.")]
    async fn random_quote(&self) -> CallToolResult {
        self.request(Method::GET, Some("random"), None)
            .await
            .map_or_else(tool_error, Reply::quote)
    }

    #[tool(
        description = "List all quotes with their lookup references. Notes and category may be null."
    )]
    async fn list_quotes(&self) -> CallToolResult {
        let reply = match self.request(Method::GET, None, None).await {
            Ok(reply) => reply,
            Err(message) => return tool_error(message),
        };
        let Some(records) = reply.body.as_array() else {
            return tool_error("The Kuotes API returned an invalid quote list.");
        };
        let entries = records
            .iter()
            .map(|record| {
                let reference = quote_reference(record)?;
                Some(json!({ "reference": reference, "quote": record }))
            })
            .collect::<Option<Vec<_>>>();
        match entries {
            Some(quotes) => CallToolResult::structured(json!({ "quotes": quotes })),
            None => tool_error("The Kuotes API returned an invalid quote in the list."),
        }
    }

    #[tool(description = "Get one quote using the lookup reference from a read or edit result.")]
    async fn get_quote(&self, Parameters(input): Parameters<Lookup>) -> CallToolResult {
        if !valid_reference(&input.reference) {
            return tool_error("Use a lookup reference returned by a quote tool.");
        }
        self.request(Method::GET, Some(&input.reference), None)
            .await
            .map_or_else(tool_error, Reply::quote)
    }

    #[tool(description = "Get the public URL for downloading the entire quote collection as JSON.")]
    async fn get_download_url(&self) -> CallToolResult {
        self.request(Method::GET, Some("download"), None)
            .await
            .map_or_else(tool_error, |reply| CallToolResult::structured(reply.body))
    }

    #[tool(
        description = "Add a quote with a required quote and author. The service sets date_added."
    )]
    async fn create_quote(&self, Parameters(quote): Parameters<NewQuote>) -> CallToolResult {
        self.request(Method::POST, None, Some(json!(quote)))
            .await
            .map_or_else(tool_error, Reply::quote)
    }

    #[tool(
        description = "Edit a quote. Omit fields to preserve them and pass null to clear notes or category. Use the returned reference for later edits."
    )]
    async fn update_quote(&self, Parameters(changes): Parameters<QuoteChanges>) -> CallToolResult {
        if !valid_reference(&changes.reference) {
            return tool_error("Use a lookup reference returned by a quote tool.");
        }
        self.request(
            Method::PATCH,
            Some(&changes.reference),
            Some(json!(changes)),
        )
        .await
        .map_or_else(tool_error, Reply::quote)
    }

    #[tool(description = "Delete one quote using its lookup reference.")]
    async fn delete_quote(&self, Parameters(input): Parameters<Lookup>) -> CallToolResult {
        if !valid_reference(&input.reference) {
            return tool_error("Use a lookup reference returned by a quote tool.");
        }
        self.request(Method::DELETE, Some(&input.reference), None)
            .await
            .map_or_else(tool_error, |reply| CallToolResult::structured(reply.body))
    }
}

#[tool_handler]
impl ServerHandler for QuoteTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Read, export and maintain the Kuotes collection.")
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    QuoteTools::setup()?
        .serve(transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::QuoteChanges;

    #[test]
    fn patch_preserves_absent_fields_and_forwards_explicit_nulls() {
        let changes: QuoteChanges = serde_json::from_value(json!({
            "reference": "example",
            "notes": null,
            "author": "Someone"
        }))
        .expect("supported patch");
        assert_eq!(
            serde_json::to_value(changes).expect("serializable patch"),
            json!({ "notes": null, "author": "Someone" })
        );
    }

    #[test]
    fn patch_rejects_null_author_and_client_supplied_date() {
        for field in [
            json!({ "reference": "example", "author": null }),
            json!({ "reference": "example", "date_added": "2026-01-01" }),
        ] {
            assert!(serde_json::from_value::<QuoteChanges>(field).is_err());
        }
    }
}
