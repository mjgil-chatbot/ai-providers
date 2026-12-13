# Architecture

`ai-providers` is the provider-runtime layer extracted from a larger chatbot
application. This repository keeps the execution and streaming boundary narrow:
it translates provider-specific CLIs and APIs into a shared stream model
without owning UI state, persistence, or higher-level workflow orchestration.

## Module layout

- `src/api.rs` exposes the provider-neutral entry points:
  `build_provider_command_string`, `call_provider_stream`, `ProviderConfig`,
  and `ProviderKind`.
- `src/config.rs` holds provider-specific configuration types and shared prompt
  helpers.
- `src/stream.rs`, `src/summary.rs`, `src/session.rs`, and `src/memory.rs`
  define the common runtime data model shared across providers.
- Provider adapters live under `src/claude`, `src/codex`, `src/gemini`,
  `src/kimi`, `src/openrouter`, and `src/qwen_code`.
- `src/sandbox.rs`, `src/sandbox_workspace.rs`, and `src/sandbox_glibc.rs`
  provide optional runsc-oriented sandbox helpers used by some CLI adapters.

## Request flow

1. Callers construct a `ProviderConfig` and optional `ProviderSession` or
   `MemoryContext`.
2. `call_provider_stream` dispatches to the provider-specific adapter.
3. The adapter runs the target CLI or HTTP request and emits normalized
   `StreamMessage` values through the caller-provided channel.
4. Provider-specific token usage and session identifiers are folded back into
   shared summary and session types before returning to the caller.

## Session resume

The transport-family configurations accept a caller-supplied `provider_id` so
services sharing one CLI can keep independent resume identifiers.
`ProviderSession::session_id` reads the provider-keyed session map first and then
checks the historical fields for that key. Old serialized sessions remain
readable. The named GLM, MiniMax and Nemotron variants still select their original
resume keys.

Rust callers constructing a complete configuration or session literal can add
`provider_id` or `session_ids`, or use the type's default for unspecified fields.
Exhaustive matches on `ProviderConfig` or `ProviderKind` need to account for the
transport-family variants.

## Claude-compatible instructions

Claude Code discovers instructions through its CLI configuration. The MiniMax
compatibility transport loads the managed global Claude instructions when
present, otherwise it uses the legacy Claude directory. It then loads
workspace `CLAUDE.md` and `.claude/CLAUDE.md` in that order for fresh and
resumed sessions. Session prompts are appended on fresh sessions.

Standalone `@path` imports resolve relative to their containing file, up to
four levels. Canonical paths stay inside their workspace or selected global
instruction directory. Duplicate paths are skipped. Fenced examples and
unavailable imports stay literal. The instruction tests use temporary roots.

## Live summary labels

`live_summary_formatter::friendly_model_label` formats transcript labels for
consumers. MiniMax uses the compact model version and variant suffix.
Gemini uses a short provider prefix and normalized variant tokens.
The formatter tests exercise provider aliases and representative model strings
without invoking the provider.

## Release contract

- `README.md` documents the public API and supported providers.
- `RUST_CHATBOT_INTEGRATION.md` describes the current host integration boundary without relying on local filesystem paths.
- `LICENSE` defines the repository license for source distribution.
- `.github/workflows/ci.yml` runs formatting, build, and test checks against
  the pinned Rust toolchain in `rust-toolchain.toml`.
