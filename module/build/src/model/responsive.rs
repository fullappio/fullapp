use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Breakpoints {
    pub small: f32,
    pub medium: f32,
    pub large: f32,
}

impl Default for Breakpoints {
    /// The original's Breakpoints flyout: Mobile up to 479, Tablet up to 767, Tablet
    /// (landscape) up to 991, Desktop everything wider (theme/17-breakpoints.png).
    fn default() -> Self { Self { small: 479.0, medium: 767.0, large: 991.0 } }
}

impl Breakpoints {
    /// Older or hand-edited projects cannot supply unordered/non-finite limits.
    pub fn normalized(self) -> Self {
        let defaults = Self::default();
        let clean = |value: f32, fallback: f32| if value.is_finite() && value >= 1.0 { value } else { fallback };
        let small = clean(self.small, defaults.small).min(99997.0);
        let medium = clean(self.medium, defaults.medium).min(99998.0).max(small + 1.0);
        let large = clean(self.large, defaults.large).min(99999.0).max(medium + 1.0);
        Self { small, medium, large }
    }

    pub fn category(self, width: f32) -> usize {
        let b = self.normalized();
        if width < b.small { 0 } else if width < b.medium { 1 } else if width < b.large { 2 } else { 3 }
    }

    pub fn range(self, category: usize) -> String {
        let b = self.normalized();
        match category {
            0 => format!("< {} px", b.small),
            1 => format!("{}–<{} px", b.small, b.medium),
            2 => format!("{}–<{} px", b.medium, b.large),
            _ => format!("≥ {} px", b.large),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Visibility {
    pub mobile: bool,
    pub tablet: bool,
    pub tablet_landscape: bool,
    pub desktop: bool,
}

impl Default for Visibility {
    fn default() -> Self { Self { mobile: true, tablet: true, tablet_landscape: true, desktop: true } }
}

impl Visibility {
    pub fn values(self) -> [bool; 4] { [self.mobile, self.tablet, self.tablet_landscape, self.desktop] }
    pub fn allows(self, breakpoints: Breakpoints, width: f32) -> bool { self.values()[breakpoints.category(width)] }
    pub fn all(self) -> bool { self.values().into_iter().all(|v| v) }

    pub fn dart(self) -> String {
        if self.all() { return "true".into(); }
        format!("responsiveVisibility(context: context, phone: {}, tablet: {}, tabletLandscape: {}, desktop: {})",
            self.mobile, self.tablet, self.tablet_landscape, self.desktop)
    }
}

