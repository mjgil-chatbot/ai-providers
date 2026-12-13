use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProviderMessage {
    pub content: String,
    pub is_user: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_content: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ProviderSession {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,

    // Legacy session fields support existing serialized sessions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claude_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glm_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimax_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qwen_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codex_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nemotron_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gemini_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub openrouter_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub omniforge_session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kimi_session_id: Option<String>,

    /// Session identifiers keyed by the provider configuration's ID.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub session_ids: HashMap<String, String>,

    #[serde(default)]
    pub messages: Vec<ProviderMessage>,
}

impl ProviderSession {
    /// Look up a session id by provider key.
    ///
    /// Checks the unified `session_ids` map first, then falls back to the
    /// legacy per-provider fields so existing persisted sessions keep working.
    pub fn session_id(&self, key: &str) -> Option<&String> {
        self.session_ids.get(key).or_else(|| match key {
            "claude" => self.claude_session_id.as_ref(),
            "glm" => self.glm_session_id.as_ref(),
            "minimax" => self.minimax_session_id.as_ref(),
            "qwen" => self.qwen_session_id.as_ref(),
            "codex" => self.codex_session_id.as_ref(),
            "nemotron" => self.nemotron_session_id.as_ref(),
            "gemini" => self.gemini_session_id.as_ref(),
            "openrouter" => self.openrouter_session_id.as_ref(),
            "omniforge" => self.omniforge_session_id.as_ref(),
            "kimi" => self.kimi_session_id.as_ref(),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_json_keeps_its_resume_id_and_shape() {
        let original = serde_json::json!({"gemini_session_id": "legacy-id", "messages": []});
        let session: ProviderSession = serde_json::from_value(original.clone()).unwrap();

        assert_eq!(
            session.session_id("gemini").map(String::as_str),
            Some("legacy-id")
        );
        assert_eq!(serde_json::to_value(session).unwrap(), original);
    }

    #[test]
    fn provider_ids_round_trip_and_take_precedence_over_legacy_fields() {
        let original = serde_json::json!({
            "gemini_session_id": "legacy-id",
            "session_ids": {"gemini": "recent", "gemini-compatible": "separate-resume"},
            "messages": []
        });
        let session: ProviderSession = serde_json::from_value(original.clone()).unwrap();

        assert_eq!(
            session.session_id("gemini").map(String::as_str),
            Some("recent")
        );
        assert_eq!(
            session.session_id("gemini-compatible").map(String::as_str),
            Some("separate-resume")
        );
        assert!(session.session_id("unconfigured").is_none());
        assert_eq!(serde_json::to_value(session).unwrap(), original);
    }
}
