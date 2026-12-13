use std::sync::atomic::AtomicBool;
use std::sync::{mpsc, Arc};

use anyhow::Result;

use crate::config::{
    ClaudeCliConfig, CodexCliConfig, GeminiCliConfig, KimiCliConfig, OpenRouterCliConfig,
    OpenRouterConfig, QwenCodeCliConfig,
};
use crate::memory::MemoryContext;
use crate::session::ProviderSession;
use crate::stream::StreamMessage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderKind {
    Claude,
    Glm,
    MiniMax,
    Codex,
    Nemotron,
    Gemini,
    Qwen,
    OpenRouter,
    Kimi,
    ClaudeCompat,
    CodexCompat,
    GeminiCli,
    QwenCli,
    KimiCli,
}

#[derive(Clone, Debug)]
pub enum ProviderConfig {
    Claude(ClaudeCliConfig),
    Glm(ClaudeCliConfig),
    MiniMax(ClaudeCliConfig),
    Qwen(QwenCodeCliConfig),
    Codex(CodexCliConfig),
    Nemotron(CodexCliConfig), // Reuses the Codex CLI adapter
    Gemini(GeminiCliConfig),
    OpenRouter(OpenRouterConfig),
    OpenRouterCli(OpenRouterCliConfig),
    Kimi(KimiCliConfig),
    ClaudeCompat(ClaudeCliConfig),
    CodexCompat(CodexCliConfig),
    GeminiCli(GeminiCliConfig),
    QwenCli(QwenCodeCliConfig),
    KimiCli(KimiCliConfig),
}

impl ProviderConfig {
    pub fn kind(&self) -> ProviderKind {
        match self {
            Self::Claude(_) => ProviderKind::Claude,
            Self::Glm(_) => ProviderKind::Glm,
            Self::MiniMax(_) => ProviderKind::MiniMax,
            Self::Qwen(_) => ProviderKind::Qwen,
            Self::Codex(_) => ProviderKind::Codex,
            Self::Nemotron(_) => ProviderKind::Nemotron,
            Self::Gemini(_) => ProviderKind::Gemini,
            Self::OpenRouter(_) => ProviderKind::OpenRouter,
            Self::OpenRouterCli(_) => ProviderKind::OpenRouter,
            Self::Kimi(_) => ProviderKind::Kimi,
            Self::ClaudeCompat(_) => ProviderKind::ClaudeCompat,
            Self::CodexCompat(_) => ProviderKind::CodexCompat,
            Self::GeminiCli(_) => ProviderKind::GeminiCli,
            Self::QwenCli(_) => ProviderKind::QwenCli,
            Self::KimiCli(_) => ProviderKind::KimiCli,
        }
    }
}

pub fn build_provider_command_string(
    config: &ProviderConfig,
    system_prompt: Option<&str>,
    query: &str,
    session: Option<&ProviderSession>,
    memory_context: Option<&MemoryContext>,
) -> String {
    match config {
        ProviderConfig::Claude(config) | ProviderConfig::ClaudeCompat(config) => {
            crate::claude::build_claude_command_string(
                system_prompt,
                session,
                session.and_then(|session| {
                    session.session_id(&config.provider_id).map(String::as_str)
                }),
                query,
                config,
            )
        }
        ProviderConfig::Glm(config) => crate::claude::build_claude_command_string(
            system_prompt,
            session,
            session.and_then(|session| session.session_id("glm").map(String::as_str)),
            query,
            config,
        ),
        ProviderConfig::MiniMax(config) => crate::claude::build_claude_command_string(
            system_prompt,
            session,
            session.and_then(|session| session.session_id("minimax").map(String::as_str)),
            query,
            config,
        ),
        ProviderConfig::Qwen(config) | ProviderConfig::QwenCli(config) => {
            crate::qwen_code::build_qwen_code_command_string(
                system_prompt,
                query,
                session,
                memory_context,
                config,
            )
        }
        ProviderConfig::Codex(config) | ProviderConfig::CodexCompat(config) => {
            crate::codex::build_codex_command_string(
                system_prompt,
                session.and_then(|session| {
                    session.session_id(&config.provider_id).map(String::as_str)
                }),
                query,
                session.and_then(|session| session.working_dir.as_deref()),
                config,
            )
        }
        ProviderConfig::Nemotron(config) => crate::codex::build_codex_command_string(
            system_prompt,
            session.and_then(|session| session.session_id("nemotron").map(String::as_str)),
            query,
            session.and_then(|session| session.working_dir.as_deref()),
            config,
        ),
        ProviderConfig::Gemini(config) | ProviderConfig::GeminiCli(config) => {
            crate::gemini::build_gemini_command_string(
                system_prompt,
                query,
                session,
                memory_context,
                config,
            )
        }
        ProviderConfig::OpenRouter(config) => crate::openrouter::build_openrouter_command_string(
            system_prompt,
            query,
            session,
            memory_context,
            config,
        ),
        ProviderConfig::OpenRouterCli(config) => {
            crate::openrouter::build_openrouter_cli_command_string(
                system_prompt,
                query,
                session,
                memory_context,
                config,
            )
        }
        ProviderConfig::Kimi(config) | ProviderConfig::KimiCli(config) => {
            crate::kimi::build_kimi_command_string(
                system_prompt,
                query,
                session,
                memory_context,
                config,
            )
        }
    }
}

pub fn call_provider_stream(
    config: &ProviderConfig,
    query: &str,
    system_prompt: Option<&str>,
    memory_context: Option<&MemoryContext>,
    session: Option<ProviderSession>,
    tx: mpsc::Sender<StreamMessage>,
    stop_signal: Arc<AtomicBool>,
) -> Result<()> {
    match config {
        ProviderConfig::Claude(config) | ProviderConfig::ClaudeCompat(config) => {
            crate::claude::call_claude_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::Glm(config) => {
            let mut config = config.clone();
            config.provider_id = "glm".to_owned();
            crate::claude::call_claude_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                &config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::MiniMax(config) => {
            let mut config = config.clone();
            config.provider_id = "minimax".to_owned();
            crate::claude::call_claude_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                &config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::Qwen(config) | ProviderConfig::QwenCli(config) => {
            crate::qwen_code::call_qwen_code_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::Codex(config) | ProviderConfig::CodexCompat(config) => {
            crate::codex::call_codex_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::Nemotron(config) => {
            let mut config = config.clone();
            config.provider_id = "nemotron".to_owned();
            crate::codex::call_codex_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                &config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::Gemini(config) | ProviderConfig::GeminiCli(config) => {
            crate::gemini::call_gemini_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                config,
                tx,
                stop_signal,
            )
        }
        ProviderConfig::OpenRouter(config) => crate::openrouter::call_openrouter_stream(
            query,
            system_prompt,
            memory_context,
            session,
            config,
            tx,
            stop_signal,
        ),
        ProviderConfig::OpenRouterCli(config) => crate::openrouter::call_openrouter_cli_stream(
            query,
            system_prompt,
            memory_context,
            session,
            config,
            tx,
            stop_signal,
        ),
        ProviderConfig::Kimi(config) | ProviderConfig::KimiCli(config) => {
            crate::kimi::call_kimi_cli_stream(
                query,
                system_prompt,
                memory_context,
                session,
                config,
                tx,
                stop_signal,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn openrouter_cli_config_reports_openrouter_kind() {
        let fixture = ProviderConfig::OpenRouterCli(OpenRouterCliConfig::default());
        let actual = fixture.kind();
        let expected = ProviderKind::OpenRouter;
        assert_eq!(actual, expected);
    }

    #[test]
    fn shared_transport_reads_its_configured_provider_id() {
        let session = ProviderSession {
            codex_session_id: Some("original-codex".into()),
            session_ids: [("codex-compatible".into(), "compatible-run".into())].into(),
            ..Default::default()
        };
        let config = ProviderConfig::CodexCompat(CodexCliConfig {
            provider_id: "codex-compatible".into(),
            ..Default::default()
        });
        let command =
            build_provider_command_string(&config, None, "continue", Some(&session), None);

        assert!(command.contains("compatible-run"));
        assert!(!command.contains("original-codex"));
    }

    #[test]
    fn named_variants_keep_their_original_resume_keys() {
        let session = ProviderSession {
            claude_session_id: Some("original-claude".into()),
            glm_session_id: Some("original-glm".into()),
            minimax_session_id: Some("original-minimax".into()),
            codex_session_id: Some("original-codex".into()),
            nemotron_session_id: Some("original-nemotron".into()),
            ..Default::default()
        };

        for (config, expected) in [
            (
                ProviderConfig::Glm(ClaudeCliConfig::default()),
                "original-glm",
            ),
            (
                ProviderConfig::MiniMax(ClaudeCliConfig::default()),
                "original-minimax",
            ),
            (
                ProviderConfig::Nemotron(CodexCliConfig::default()),
                "original-nemotron",
            ),
        ] {
            let command =
                build_provider_command_string(&config, None, "continue", Some(&session), None);
            assert!(command.contains(expected), "{command}");
        }
    }
}
