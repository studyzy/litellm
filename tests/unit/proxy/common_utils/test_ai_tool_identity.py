import pytest

from litellm.proxy.common_utils.ai_tool_identity import ai_tool_id


@pytest.mark.parametrize(
    ("user_agent", "expected"),
    (
        ("claude-cli/2.0 (cli, external)", "claude-code"),
        ("claude-cli/2.1.317 (external, claude-desktop-3p, agent-sdk/0.3.317)", "claude-desktop"),
        ("claude-cli/2.1.319 (external, claude-desktop)", "claude-desktop"),
        (" CODEX/1.2 ", "codex"),
        ("CLI/2.189.0 CodeBuddy/2.189.0", "codebuddy-code"),
        ("CodeBuddy/2.185.0 CLI/2.185.0", "codebuddy-code"),
        ("CodeBuddyIDE/5.0.0 CodeBuddy/2.188.1", "codebuddy-ide"),
        ("CodeBuddy/2.185.0", "codebuddy-ide"),
        (
            "codex_exec/0.175.0 (Linux Unknown; x86_64) codebuddy/1.122.1 (codex_exec; 0.175.0)",
            "codex",
        ),
        (
            "codex-tui/0.175.0 (Linux Unknown; x86_64) codebuddy/1.122.1 (codex-tui; 0.175.0)",
            "codex",
        ),
        ("CLI/2.0 SomethingElse/1.0", "user-agent:cli"),
        ("WorkBuddy/5.11.3 WorkBuddy/5.11.3 CLI/2.176.0", "workbuddy"),
        ("WorkBuddy", "workbuddy"),
        ("cursor/1.2", "cursor"),
        ("GitHub-Copilot-Chat/1.2", "copilot"),
        ("opencode/1.2", "opencode"),
        ("google-antigravity/1.2", "antigravity"),
        ("GeminiCLI/1.2", "gemini-cli"),
        ("MyClient/2.0 (toolkit)", "user-agent:myclient"),
        (" -invalid-client/2.0", None),
        ("", None),
        (None, None),
    ),
)
def test_normalizes_known_ai_tools_and_falls_back_to_the_user_agent_product(
    user_agent: str | None, expected: str | None
) -> None:
    assert ai_tool_id(user_agent) == expected
