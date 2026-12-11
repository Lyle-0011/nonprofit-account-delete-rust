use reqwest::{Client, Method, StatusCode};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fmt;
use tokio::time::{sleep, Duration};

pub mod account_deletion;

pub const BASE_URL: &str = "https://api.infrai.cc";
pub const CANONICAL_IMPORT: &str = "infrai.auth.session.list_for_user";

#[derive(Debug)]
pub enum InfraiError {
    Transport(reqwest::Error),
    Decode(serde_json::Error),
    Api { status: u16, code: String, message: String },
}

impl fmt::Display for InfraiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(e) => write!(f, "transport error: {e}"),
            Self::Decode(e) => write!(f, "response decode error: {e}"),
            Self::Api { status, code, message } => write!(f, "Infrai {status} {code}: {message}"),
        }
    }
}

impl std::error::Error for InfraiError {}

#[derive(Debug, Deserialize)]
struct Envelope {
    ok: bool,
    data: Option<Value>,
    error: Option<Value>,
    metadata: Option<Value>,
}

#[derive(Clone)]
pub struct InfraiClient {
    http: Client,
    key: String,
    base_url: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = std::env::var("INFRAI_API_KEY").map_err(|_| InfraiError::Api {
            status: 0,
            code: "MISSING_ENV".into(),
            message: "set INFRAI_API_KEY".into(),
        })?;
        Ok(Self { http: Client::new(), key, base_url: BASE_URL.into() })
    }

    async fn request(&self, method: Method, path: &str, body: Option<Value>) -> Result<Envelope, InfraiError> {
        let mut delay = Duration::from_millis(250);
        for attempt in 0..4 {
            let mut request = self.http.request(method.clone(), format!("{}{}", self.base_url, path))
                .bearer_auth(&self.key).header("Accept", "application/json");
            if let Some(value) = body.clone() { request = request.json(&value); }
            let response = request.send().await.map_err(InfraiError::Transport)?;
            let status = response.status();
            let retry_after = response.headers().get("Retry-After").and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
            let raw = response.text().await.map_err(InfraiError::Transport)?;
            let envelope: Envelope = serde_json::from_str(&raw).map_err(InfraiError::Decode)?;
            if status == StatusCode::TOO_MANY_REQUESTS && attempt < 3 {
                sleep(Duration::from_secs(retry_after.unwrap_or(delay.as_secs().max(1)))).await;
                delay *= 2;
                continue;
            }
            if !envelope.ok {
                let error = envelope.error.clone().unwrap_or_else(|| json!({}));
                let code = error.get("code").and_then(Value::as_str).unwrap_or("API_ERROR").to_string();
                let message = error.get("message").and_then(Value::as_str).unwrap_or("request rejected").to_string();
                return Err(InfraiError::Api { status: status.as_u16(), code, message });
            }
            return Ok(envelope);
        }
        unreachable!()
    }

    pub async fn auth_session_list_for_user(&self, user_id: &str) -> Result<Vec<String>, InfraiError> {
        let env = self.request(Method::GET, &format!("/v1/auth/session/list_for_user/{user_id}"), None).await?;
        Ok(env.data.unwrap_or_else(|| json!([])).as_array().into_iter().flatten()
            .filter_map(|v| v.get("session_id").and_then(Value::as_str).map(str::to_owned)).collect())
    }

    pub async fn auth_session_revoke(&self, session_id: &str) -> Result<(), InfraiError> {
        self.request(Method::POST, &format!("/v1/auth/session/revoke/{session_id}"), Some(json!({"session_id": session_id}))).await?;
        Ok(())
    }

    pub async fn account_keys_revoke(&self, key_id: &str) -> Result<(), InfraiError> {
        self.request(Method::DELETE, &format!("/v1/account/keys/revoke/{key_id}"), None).await?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteDecision { Ready, RefuseWithoutConfirmation }

pub fn deletion_decision(confirmed: bool, receipt_count: usize, reminder_count: usize) -> DeleteDecision {
    if confirmed && (receipt_count > 0 || reminder_count > 0) { DeleteDecision::Ready } else { DeleteDecision::RefuseWithoutConfirmation }
}
