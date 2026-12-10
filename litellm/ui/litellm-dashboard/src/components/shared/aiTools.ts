import claude from "../../../public/assets/logos/claude.svg";
import codebuddy from "../../../public/assets/logos/codebuddy.svg";
import cursor from "../../../public/assets/logos/cursor.svg";
import workbuddy from "../../../public/assets/logos/workbuddy.svg";
import copilot from "../../../public/assets/logos/github_copilot.svg";
import codex from "../../../public/assets/logos/codex.svg";
import opencode from "../../../public/assets/moyai/logos/opencode.svg";
import antigravity from "../../../public/assets/logos/antigravity-color.svg";
import gemini from "../../../public/assets/logos/gemini-color.svg";

export const AI_TOOLS = [
  {
    id: "claude-desktop",
    label: "Claude Desktop",
    logo: claude.src,
    match: /^claude[-_ ]desktop\b|^claude-cli\/\S+\s+\((?:[^)]*,\s*)?claude-desktop(?:-3p)?\s*[,)]/i,
  },
  {
    id: "claude-code",
    label: "Claude Code",
    logo: claude.src,
    match: /^(claude[-_ ]code|claude-user)\b|^claude-cli\/\S+\s+\((?:[^)]*,\s*)?cli\s*[,)]/i,
  },
  {
    id: "codebuddy-code",
    label: "CodeBuddy CLI",
    logo: codebuddy.src,
    match: /^(?:cli\b.*codebuddy(?:[/_\s-]|$)|codebuddy(?:[/_\s-]|$).*\bcli\b)/i,
  },
  {
    id: "codebuddy-ide",
    label: "CodeBuddy IDE",
    logo: codebuddy.src,
    match: /^(?:codebuddy[-_ ]?ide\b|codebuddy(?:[/_\s-]|$))/i,
  },
  { id: "workbuddy", label: "WorkBuddy", logo: workbuddy.src, match: /^workbuddy\b|^cli\b.*workbuddy(?:[/_\s-]|$)/i },
  { id: "cursor", label: "Cursor", logo: cursor.src, match: /^cursor\b/i },
  {
    id: "copilot",
    label: "GitHub Copilot",
    logo: copilot.src,
    match: /^(github[-_ ]?copilot(?:[-_ ]?chat)?|copilot)\b/i,
  },
  { id: "codex", label: "Codex", logo: codex.src, match: /^codex(?:[ _/-]|$)/i },
  { id: "opencode", label: "OpenCode", logo: opencode.src, match: /^opencode\b/i },
  { id: "antigravity", label: "Antigravity", logo: antigravity.src, match: /^(?:google[-_ ])?antigravity\b/i },
  { id: "gemini-cli", label: "Gemini CLI", logo: gemini.src, match: /^gemini[-_ ]?cli\b/i },
] as const;

export type AIToolId = (typeof AI_TOOLS)[number]["id"];
export const aiToolById = (id: string) => AI_TOOLS.find((tool) => tool.id === id);

export const aiToolForUserAgent = (userAgent: string) => AI_TOOLS.find((tool) => tool.match.test(userAgent.trim()));

export type AIToolBudgetId = AIToolId | `user-agent:${string}`;

export const isAIToolBudgetId = (id: string): id is AIToolBudgetId =>
  aiToolById(id) !== undefined || /^user-agent:[a-z0-9][a-z0-9_.-]{0,127}$/.test(id);

export const aiToolBudgetIdForUserAgent = (value: string): AIToolBudgetId | null => {
  const agent = value.trim();
  const tool = aiToolForUserAgent(agent);
  if (tool) return tool.id;
  const product = /^[A-Za-z0-9][A-Za-z0-9_.-]{0,127}(?=[/\s]|$)/.exec(agent)?.[0];
  return product ? `user-agent:${product.toLowerCase()}` : null;
};
