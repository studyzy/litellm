//! The AI coding tool a request's `User-Agent` names.

use std::sync::LazyLock;

use regex::{Regex, RegexBuilder};

const KNOWN: [(&str, &str); 11] = [
    (
        "claude-desktop",
        r"^claude[-_ ]desktop\b|^claude-cli/\S+\s+\((?:[^)]*,\s*)?claude-desktop(?:-3p)?\s*[,)]",
    ),
    (
        "claude-code",
        r"^(claude[-_ ]code|claude-user)\b|^claude-cli/\S+\s+\((?:[^)]*,\s*)?cli\s*[,)]",
    ),
    (
        "codebuddy-code",
        r"^(?:cli\b.*codebuddy(?:[/_\s-]|$)|codebuddy(?:[/_\s-]|$).*\bcli\b)",
    ),
    (
        "codebuddy-ide",
        r"^(?:codebuddy[-_ ]?ide\b|codebuddy(?:[/_\s-]|$))",
    ),
    ("workbuddy", r"^workbuddy\b|^cli\b.*workbuddy(?:[/_\s-]|$)"),
    ("codex", r"^codex(?:[ _/-]|$)"),
    ("cursor", r"^cursor\b"),
    (
        "copilot",
        r"^(github[-_ ]?copilot(?:[-_ ]?chat)?|copilot)\b",
    ),
    ("opencode", r"^opencode\b"),
    ("antigravity", r"^(?:google[-_ ])?antigravity\b"),
    ("gemini-cli", r"^gemini[-_ ]?cli\b"),
];

#[expect(
    clippy::expect_used,
    reason = "the patterns are constants a test compiles"
)]
fn compile(pattern: &str) -> Regex {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .expect("a constant pattern compiles")
}

static TOOLS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    KNOWN
        .iter()
        .map(|(tool, pattern)| (*tool, compile(pattern)))
        .collect()
});

static PRODUCT: LazyLock<Regex> =
    LazyLock::new(|| compile(r"^([A-Za-z0-9][A-Za-z0-9_.-]{0,127})(?:[/\s]|$)"));

/// The tool id for `user_agent`: a known tool's id, `user-agent:<product>` for any other
/// product token, or `None` when the header names no product.
pub fn ai_tool_id(user_agent: &str) -> Option<String> {
    let agent = user_agent.trim();
    if let Some((tool, _)) = TOOLS.iter().find(|(_, pattern)| pattern.is_match(agent)) {
        return Some((*tool).to_owned());
    }
    let product = PRODUCT.captures(agent)?.get(1)?.as_str();
    Some(format!("user-agent:{}", product.to_ascii_lowercase()))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::claude_code("claude-code/1.0", Some("claude-code"))]
    #[case::claude_cli("claude-cli/2.1.0 (external, cli)", Some("claude-code"))]
    #[case::claude_desktop("claude-cli/2.1.0 (external, claude-desktop)", Some("claude-desktop"))]
    #[case::claude_desktop_third_party(
        "claude-cli/2.1.0 (claude-desktop-3p, x)",
        Some("claude-desktop")
    )]
    #[case::codebuddy_code("CLI/2.189.0 CodeBuddy/2.189.0", Some("codebuddy-code"))]
    #[case::codebuddy_code_reversed_tokens(
        "CodeBuddy/2.185.0 CLI/2.185.0",
        Some("codebuddy-code")
    )]
    #[case::codebuddy_ide(
        "CodeBuddyIDE/5.0.0 CodeBuddy/2.188.1 Agent/CBC/0.2.0",
        Some("codebuddy-ide")
    )]
    #[case::codebuddy_plain("CodeBuddy/2.185.0", Some("codebuddy-ide"))]
    #[case::codex_exec_names_codebuddy(
        "codex_exec/0.175.0 (Linux Unknown; x86_64) codebuddy/1.122.1 (codex_exec; 0.175.0)",
        Some("codex")
    )]
    #[case::codex_tui_names_codebuddy(
        "codex-tui/0.175.0 (Linux Unknown; x86_64) codebuddy/1.122.1 (codex-tui; 0.175.0)",
        Some("codex")
    )]
    #[case::cli_without_codebuddy("CLI/2.0 SomethingElse/1.0", Some("user-agent:cli"))]
    #[case::workbuddy("WorkBuddy/5.11.3 WorkBuddy/5.11.3 CLI/2.176.0", Some("workbuddy"))]
    #[case::workbuddy_bare("WorkBuddy", Some("workbuddy"))]
    #[case::codex("codex_cli_rs/1.0", Some("codex"))]
    #[case::codex_is_a_whole_word("codexium/1.0", Some("user-agent:codexium"))]
    #[case::cursor("Cursor/1.0", Some("cursor"))]
    #[case::copilot("GitHubCopilotChat/0.30", Some("copilot"))]
    #[case::opencode("opencode/0.3", Some("opencode"))]
    #[case::antigravity("google-antigravity/1", Some("antigravity"))]
    #[case::gemini_cli("GeminiCLI/0.1", Some("gemini-cli"))]
    #[case::unknown_product("  MyAgent/2.0 (linux)", Some("user-agent:myagent"))]
    #[case::no_product("(compatible)", None)]
    #[case::empty("", None)]
    fn a_user_agent_names_its_tool(#[case] user_agent: &str, #[case] tool: Option<&str>) {
        assert_eq!(ai_tool_id(user_agent).as_deref(), tool);
    }
}
