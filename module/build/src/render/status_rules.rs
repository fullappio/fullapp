#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SyncStatus {
    #[default]
    Synced,
    Pending,
    Sent,
    TimedOut,
}

impl SyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            SyncStatus::Synced => "Synced",
            SyncStatus::Pending => "Syncing...",
            SyncStatus::Sent => "Saved",
            SyncStatus::TimedOut => "Not synced",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            SyncStatus::Synced => "Project is in sync with the server",
            SyncStatus::Pending => "Changes are being saved, please don't close this page or app",
            SyncStatus::Sent => "Changes have saved to the server",
            SyncStatus::TimedOut => "Timed out while syncing with server, project may not be up-to-date",
        }
    }

    pub fn icon(self) -> Option<char> {
        match self {
            SyncStatus::Pending => None,
            SyncStatus::TimedOut => Some('\u{e633}'),
            SyncStatus::Synced | SyncStatus::Sent => Some('\u{e66e}'),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisStatus {
    NotSupported,
    ProjectGenerating,
    ProjectGenerationFailed,
    PubGetRunning,
    PubGetFailed,
    DependenciesOutdated,
    AnalyzerInitializing,
    AnalyzerInitializationFailed,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisIcon {
    Ready,
    Progress,
    Failed,
    Unsupported,
}

impl AnalysisStatus {
    pub fn label(self) -> String {
        let base = match self {
            AnalysisStatus::NotSupported => "Code Analyzer Not Supported",
            AnalysisStatus::ProjectGenerating => "Project code generating",
            AnalysisStatus::ProjectGenerationFailed => "Project code generation failed",
            AnalysisStatus::PubGetRunning => "Running pub get",
            AnalysisStatus::PubGetFailed => "Pub get failed",
            AnalysisStatus::DependenciesOutdated => "Dependencies outdated",
            AnalysisStatus::AnalyzerInitializing => "Initializing analyzer",
            AnalysisStatus::AnalyzerInitializationFailed => "Analyzer initialization failed",
            AnalysisStatus::Ready => "Analyzer ready",
        };
        match self {
            AnalysisStatus::ProjectGenerating | AnalysisStatus::PubGetRunning | AnalysisStatus::AnalyzerInitializing => format!("{base}…"),
            _ => base.to_string(),
        }
    }

    pub fn icon(self) -> AnalysisIcon {
        match self {
            AnalysisStatus::Ready => AnalysisIcon::Ready,
            AnalysisStatus::ProjectGenerating | AnalysisStatus::PubGetRunning | AnalysisStatus::AnalyzerInitializing => AnalysisIcon::Progress,
            AnalysisStatus::NotSupported => AnalysisIcon::Unsupported,
            _ => AnalysisIcon::Failed,
        }
    }
}

pub const ANALYZER_NOT_INITIALIZED: &str = "Analyzer not initialized";
pub const REFRESH_ANALYZER: &str = "Refresh analyzer";
pub const INITIALIZE_ANALYZER: &str = "Initialize analyzer";
pub const WARNING_COLOR: [u8; 3] = [0xFB, 0x8C, 0x00];

pub fn issue_label(count: usize, singular: &str, plural: &str) -> String {
    match count {
        0 => plural.to_string(),
        1 => format!("1 {singular}"),
        n => format!("{n} {plural}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_follow_the_decompiled_tables() {
        assert_eq!(SyncStatus::Pending.label(), "Syncing...");
        assert_eq!(SyncStatus::Sent.label(), "Saved");
        assert_eq!(SyncStatus::TimedOut.icon(), Some('\u{e633}'));
        assert_eq!(AnalysisStatus::PubGetRunning.label(), "Running pub get…");
        assert_eq!(AnalysisStatus::PubGetFailed.label(), "Pub get failed");
        assert_eq!(AnalysisStatus::Ready.icon(), AnalysisIcon::Ready);
        assert_eq!(issue_label(1, "Warning", "Warnings"), "1 Warning");
        assert_eq!(issue_label(0, "Error", "Errors"), "Errors");
        assert_eq!(issue_label(6, "Suggestion", "Suggestions"), "6 Suggestions");
    }
}
