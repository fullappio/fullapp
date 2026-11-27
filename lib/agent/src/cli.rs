use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cli {
    Claude,
    Codex,
    Gemini,
    Antigravity,
}

pub const ALL: [Cli; 4] = [Cli::Claude, Cli::Codex, Cli::Gemini, Cli::Antigravity];

impl Cli {
    pub fn name(self) -> &'static str {
        match self {
            Cli::Claude => "Claude Code",
            Cli::Codex => "Codex",
            Cli::Gemini => "Gemini CLI",
            Cli::Antigravity => "Antigravity",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Cli::Claude => "claude",
            Cli::Codex => "codex",
            Cli::Gemini => "gemini",
            Cli::Antigravity => "antigravity",
        }
    }

    pub fn bin(self) -> &'static str {
        match self {
            Cli::Claude => "claude",
            Cli::Codex => "codex",
            Cli::Gemini => "gemini",
            Cli::Antigravity => "agy",
        }
    }

    pub fn install(self) -> &'static str {
        match self {
            Cli::Claude => "curl -fsSL https://claude.ai/install.sh | bash",
            Cli::Codex => "npm install -g @openai/codex",
            Cli::Gemini => "npm install -g @google/gemini-cli",
            Cli::Antigravity => "curl -fsSL https://antigravity.google/cli/install.sh | bash",
        }
    }

    pub fn docs(self) -> &'static str {
        match self {
            Cli::Claude => "https://docs.claude.com/en/docs/claude-code",
            Cli::Codex => "https://developers.openai.com/codex/cli",
            Cli::Gemini => "https://github.com/google-gemini/gemini-cli",
            Cli::Antigravity => "https://antigravity.google/product/antigravity-cli",
        }
    }

    pub fn sign_in(self) -> (&'static str, &'static str) {
        match self {
            Cli::Claude => ("claude auth login", "Claude authentication is required. Sign in with your Claude account in the browser that opens."),
            Cli::Codex => ("codex login", "Sign in with your ChatGPT account to access Codex."),
            Cli::Gemini => ("gemini", "Type /auth in the terminal below, then pick \"Login with Google\" (or paste a Gemini API key)."),
            Cli::Antigravity => ("agy", "Sign in with your Google account when Antigravity asks."),
        }
    }

    pub fn can_continue(self) -> bool {
        matches!(self, Cli::Claude | Cli::Antigravity)
    }

    pub fn locate(self) -> Option<PathBuf> {
        fullapp_platform::tools::find_tool(self.bin())
    }
}
