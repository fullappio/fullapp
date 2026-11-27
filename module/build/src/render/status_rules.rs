//! Status bar rules decompiled from FlutterFlow 7.2.41 (App.framework,
//! SHA-256 f83aba2e…e0). Addresses and evidence: MECHANICS.md, first section,
//! and evidence/editor-chrome-deep20261112.

/// `SyncStatus` (pool objects synced 0 / pending 1 / sent 2 / timedOut 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SyncStatus {
    #[default]
    Synced,
    Pending,
    Sent,
    TimedOut,
}

impl SyncStatus {
    /// `SyncIndicator::build` 0x272e6c4: label by index (PP+0xf5f48..0xf5f60).
    pub fn label(self) -> &'static str {
        match self {
            SyncStatus::Synced => "Synced",
            SyncStatus::Pending => "Syncing...",
            SyncStatus::Sent => "Saved",
            SyncStatus::TimedOut => "Not synced",
        }
    }

    /// Same function: tooltip by index (PP+0xf5f68..0xf5f80).
    pub fn tooltip(self) -> &'static str {
        match self {
            SyncStatus::Synced => "Project is in sync with the server",
            SyncStatus::Pending => "Changes are being saved, please don't close this page or app",
            SyncStatus::Sent => "Changes have saved to the server",
            SyncStatus::TimedOut => "Timed out while syncing with server, project may not be up-to-date",
        }
    }

    /// Icon: pending draws a progress indicator (None); timedOut uses Lucide300
    /// 0xe633 (cloud-alert); synced and sent use Lucide300 0xe66e (cloud-check).
    pub fn icon(self) -> Option<char> {
        match self {
            SyncStatus::Pending => None,
            SyncStatus::TimedOut => Some('\u{e633}'),
            SyncStatus::Synced | SyncStatus::Sent => Some('\u{e66e}'),
        }
    }
}

/// `CustomCodeAnalysisStatus`, in the original's index order.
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

/// How the status widget draws its leading icon (`toStatusWidget` 0x1cd3d20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnalysisIcon {
    /// Lucide300 0xe06c check in the theme's success colour (Ready).
    Ready,
    /// Circular progress indicator (generating, pub get running, initializing).
    Progress,
    /// Lucide300 0xe077 circle-alert in the error colour (failures).
    Failed,
    /// Lucide300 0xe077 in Color(0xFFFB8C00) (not supported).
    Unsupported,
}

impl AnalysisStatus {
    /// `_analyzerLabel` 0x270b320: label by index (PP+0xdd968..0xdd9a8); the
    /// three running states end with "…" (PP+0x7d928).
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

/// Text shown when the analyzer has not been initialised (`_analyzerLabel`, PP+0xdd9b0).
pub const ANALYZER_NOT_INITIALIZED: &str = "Analyzer not initialized";
/// Refresh button tooltips in `ProjectBottomBar::build` 0x2708a44 (PP+0xdd958 / 0xdd950).
pub const REFRESH_ANALYZER: &str = "Refresh analyzer";
pub const INITIALIZE_ANALYZER: &str = "Initialize analyzer";
/// Warning colour in the modern chrome (`ProjectErrorsButton::build` 0x270be84, PP+0x1fdb0).
pub const WARNING_COLOR: [u8; 3] = [0xFB, 0x8C, 0x00];

/// Issue labels: a count of exactly one uses the singular (Smi compare with 2
/// in 0x270be84 and `_ProjectWarningsButtonState::build` 0x1d061f8); a zero
/// count shows the bare label, as the tour frames show.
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
