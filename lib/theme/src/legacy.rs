use crate::Role;
use egui::Color32;

pub mod chrome {
    use egui::Color32;

    pub const BG: Color32 = Color32::from_rgb(0x13, 0x14, 0x16);
    pub const PANEL: Color32 = Color32::from_rgb(0x17, 0x18, 0x1C);
    pub const PANEL2: Color32 = Color32::from_rgb(0x1E, 0x20, 0x24);
    pub const BORDER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x31);
    pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE7, 0xEA);
    pub const MUTED: Color32 = Color32::from_rgb(0x96, 0x9A, 0xA1);
    pub const ACCENT: Color32 = Color32::from_rgb(0x4B, 0x39, 0xEF);
    pub const ACCENT_HI: Color32 = Color32::from_rgb(0x6A, 0x5C, 0xF5);
    pub const ROW_SELECTED: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x40);
    pub const HOVER: Color32 = Color32::from_rgb(0x2A, 0x2C, 0x33);
}

pub mod ui {
    use egui::Color32;

    pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x3A, 0x3C, 0x42);
    pub const FIELD_EDGE: Color32 = Color32::from_rgb(0x33, 0x3C, 0x43);
    pub const FIELD_EDGE_HOVER: Color32 = Color32::from_rgb(0x45, 0x4D, 0x55);
    pub const SEGMENT_WELL: Color32 = Color32::from_rgb(0x1C, 0x20, 0x26);
    pub const SEGMENT_EDGE: Color32 = Color32::from_rgb(0x26, 0x2C, 0x32);
    pub const SEGMENT_CHIP: Color32 = Color32::from_rgb(0x11, 0x12, 0x15);
    pub const SEGMENT_CHIP_EDGE: Color32 = Color32::from_rgb(0x22, 0x27, 0x2D);
    pub const SEGMENT_TEXT_CHIP: Color32 = Color32::from_rgb(0x14, 0x15, 0x18);
    pub const SLIDER_RAIL: Color32 = Color32::from_rgb(0x33, 0x3b, 0x44);
    pub const FIELD_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);
    pub const ICON_BUTTON_EDGE: Color32 = Color32::from_rgb(0x25, 0x2a, 0x30);
}

pub mod control {
    use egui::Color32;

    pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF5, 0xF7);
    pub const MUTED: Color32 = Color32::from_rgb(0x91, 0x9A, 0xA4);
    pub const PANEL: Color32 = Color32::from_rgb(0x16, 0x18, 0x1B);
    pub const CARD: Color32 = Color32::from_rgb(0x15, 0x18, 0x1A);
    pub const FIELD_BORDER: Color32 = Color32::from_rgb(0x2E, 0x34, 0x3B);
    pub const RULE: Color32 = Color32::from_rgb(0x1C, 0x1F, 0x23);
    pub const CHIP_BORDER: Color32 = Color32::from_rgb(0x23, 0x27, 0x2C);
    pub const CARD_BORDER: Color32 = Color32::from_rgb(0x23, 0x26, 0x2D);
    pub const CARD_EDGE: Color32 = Color32::from_rgb(0x22, 0x27, 0x2D);
    pub const MENU_HIGHLIGHT: Color32 = Color32::from_rgb(0x23, 0x28, 0x2E);
    pub const SWITCH_OFF: Color32 = Color32::from_rgb(0x2E, 0x33, 0x3A);
    pub const TIP_BORDER: Color32 = Color32::from_rgb(0x24, 0x28, 0x2E);
    pub const PILL: Color32 = Color32::from_rgb(0x22, 0x27, 0x2E);
    pub const TRACK: Color32 = Color32::from_rgb(0x23, 0x27, 0x2E);
    pub const POPUP_BORDER: Color32 = Color32::from_rgb(0x1F, 0x23, 0x28);

    pub const ACCENT: Color32 = Color32::from_rgb(0x41, 0x36, 0xE6);
    pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x36, 0x2C, 0xBE);
    pub const ACCENT_DISABLED: Color32 = Color32::from_rgb(0x2A, 0x26, 0x78);
    pub const ACCENT_DISABLED_TEXT: Color32 = Color32::from_rgb(0x80, 0x81, 0x84);
    pub const LINK: Color32 = Color32::from_rgb(0xAE, 0xA5, 0xFB);
    pub const LINK_BLUE: Color32 = Color32::from_rgb(0x55, 0x4B, 0xF5);

    pub const ERROR: Color32 = Color32::from_rgb(0xCA, 0x4C, 0x3A);
    pub const ERROR_TEXT: Color32 = Color32::from_rgb(0xD8, 0x4E, 0x3A);
    pub const DANGER: Color32 = Color32::from_rgb(0xD5, 0x62, 0x53);
    pub const DANGER_FILL: Color32 = Color32::from_rgb(0x24, 0x1E, 0x20);
    pub const TRASH_RED: Color32 = Color32::from_rgb(0xD5, 0x62, 0x54);
    pub const RED_FILL: Color32 = Color32::from_rgb(0x24, 0x1D, 0x20);
    pub const RED_EDGE: Color32 = Color32::from_rgb(0x4B, 0x2C, 0x2C);
    pub const NOT_DEPLOYED: Color32 = Color32::from_rgb(0xE0, 0x5A, 0x48);

    pub const GREEN: Color32 = Color32::from_rgb(0x41, 0x91, 0x86);
    pub const CHECK_GREEN: Color32 = Color32::from_rgb(0x3C, 0xC2, 0x7A);
    pub const DEPLOYED: Color32 = Color32::from_rgb(0x39, 0xC5, 0xB0);

    pub const AMBER: Color32 = Color32::from_rgb(0xF5, 0x9E, 0x0B);
    pub const AMBER_FILL: Color32 = Color32::from_rgb(0x21, 0x1E, 0x1A);
    pub const AMBER_EDGE: Color32 = Color32::from_rgb(0x52, 0x39, 0x17);
    pub const WARN: Color32 = Color32::from_rgb(0xBF, 0x74, 0x1E);
    pub const WARN_EDGE: Color32 = Color32::from_rgb(0x46, 0x33, 0x19);
    pub const CAUTION: Color32 = Color32::from_rgb(0xF0, 0xA5, 0x3B);
    pub const CAUTION_FILL: Color32 = Color32::from_rgb(0x24, 0x1F, 0x16);
    pub const CAUTION_EDGE: Color32 = Color32::from_rgb(0x5A, 0x43, 0x1C);
    pub const ORANGE: Color32 = Color32::from_rgb(0xF8, 0x79, 0x39);
    pub const VARIABLE_ORANGE: Color32 = Color32::from_rgb(0xDD, 0x97, 0x6D);

    pub const EDITOR_FIELD_BORDER: Color32 = Color32::from_rgb(0x25, 0x2A, 0x30);
    pub const EDITOR_CARD_BORDER: Color32 = Color32::from_rgb(0x26, 0x2B, 0x34);
    pub const EDITOR_CARD_FILL: Color32 = Color32::from_rgb(0x16, 0x19, 0x1D);
    pub const EDITOR_SWITCH_OFF: Color32 = Color32::from_rgb(0x33, 0x3B, 0x44);
    pub const ADD_DISABLED: Color32 = Color32::from_rgb(0x7B, 0x7D, 0x80);
    pub const ADD_EDGE: Color32 = Color32::from_rgb(0x21, 0x25, 0x29);
}

pub mod build {
    use egui::Color32;

    pub const RED: Color32 = Color32::from_rgb(0xF0, 0x5A, 0x63);
    pub const YELLOW: Color32 = Color32::from_rgb(0xF2, 0xC5, 0x4B);
}

pub const PAIRS: &[(&str, Color32, Role)] = &[
    ("chrome::BG", chrome::BG, Role::BgWindow),
    ("chrome::PANEL", chrome::PANEL, Role::SurfacePanel),
    ("chrome::PANEL2", chrome::PANEL2, Role::SurfaceRaised),
    ("chrome::BORDER", chrome::BORDER, Role::Line),
    ("chrome::TEXT", chrome::TEXT, Role::Text),
    ("chrome::MUTED", chrome::MUTED, Role::TextMuted),
    ("chrome::ACCENT", chrome::ACCENT, Role::Accent),
    ("chrome::ACCENT_HI", chrome::ACCENT_HI, Role::AccentHover),
    ("chrome::ROW_SELECTED", chrome::ROW_SELECTED, Role::Selection),
    ("chrome::HOVER", chrome::HOVER, Role::Hover),
    ("ui::SWITCH_OFF", ui::SWITCH_OFF, Role::SwitchOff),
    ("ui::FIELD_EDGE", ui::FIELD_EDGE, Role::FieldEdge),
    ("ui::FIELD_EDGE_HOVER", ui::FIELD_EDGE_HOVER, Role::FieldEdgeHover),
    ("ui::SEGMENT_WELL", ui::SEGMENT_WELL, Role::SegmentWell),
    ("ui::SEGMENT_EDGE", ui::SEGMENT_EDGE, Role::SegmentEdge),
    ("ui::SEGMENT_CHIP", ui::SEGMENT_CHIP, Role::SegmentChip),
    ("ui::SEGMENT_CHIP_EDGE", ui::SEGMENT_CHIP_EDGE, Role::SegmentChipEdge),
    ("ui::SEGMENT_TEXT_CHIP", ui::SEGMENT_TEXT_CHIP, Role::SegmentChipPlain),
    ("ui::SLIDER_RAIL", ui::SLIDER_RAIL, Role::SliderRail),
    ("ui::FIELD_FILL", ui::FIELD_FILL, Role::FieldFill),
    ("ui::ICON_BUTTON_EDGE", ui::ICON_BUTTON_EDGE, Role::IconButtonEdge),
    ("control::TEXT", control::TEXT, Role::FormText),
    ("control::MUTED", control::MUTED, Role::FormTextMuted),
    ("control::PANEL", control::PANEL, Role::FormSurface),
    ("control::CARD", control::CARD, Role::FormCard),
    ("control::FIELD_BORDER", control::FIELD_BORDER, Role::FormFieldEdge),
    ("control::RULE", control::RULE, Role::FormRule),
    ("control::CHIP_BORDER", control::CHIP_BORDER, Role::FormChipEdge),
    ("control::CARD_BORDER", control::CARD_BORDER, Role::FormCardEdge),
    ("control::CARD_EDGE", control::CARD_EDGE, Role::FormCardLine),
    ("control::MENU_HIGHLIGHT", control::MENU_HIGHLIGHT, Role::FormHover),
    ("control::SWITCH_OFF", control::SWITCH_OFF, Role::FormSwitchOff),
    ("control::TIP_BORDER", control::TIP_BORDER, Role::FormTipEdge),
    ("control::PILL", control::PILL, Role::FormPill),
    ("control::TRACK", control::TRACK, Role::FormTrack),
    ("control::POPUP_BORDER", control::POPUP_BORDER, Role::FormPopupEdge),
    ("control::ACCENT", control::ACCENT, Role::FormAccent),
    ("control::ACCENT_HOVER", control::ACCENT_HOVER, Role::FormAccentHover),
    ("control::ACCENT_DISABLED", control::ACCENT_DISABLED, Role::FormAccentDisabled),
    ("control::ACCENT_DISABLED_TEXT", control::ACCENT_DISABLED_TEXT, Role::FormAccentDisabledText),
    ("control::LINK", control::LINK, Role::FormLink),
    ("control::LINK_BLUE", control::LINK_BLUE, Role::FormLinkStrong),
    ("control::ERROR", control::ERROR, Role::Error),
    ("control::ERROR_TEXT", control::ERROR_TEXT, Role::ErrorText),
    ("control::DANGER", control::DANGER, Role::Danger),
    ("control::DANGER_FILL", control::DANGER_FILL, Role::DangerFill),
    ("control::TRASH_RED", control::TRASH_RED, Role::DangerIcon),
    ("control::RED_FILL", control::RED_FILL, Role::DangerSurface),
    ("control::RED_EDGE", control::RED_EDGE, Role::DangerEdge),
    ("control::NOT_DEPLOYED", control::NOT_DEPLOYED, Role::StatusOff),
    ("control::GREEN", control::GREEN, Role::SuccessMuted),
    ("control::CHECK_GREEN", control::CHECK_GREEN, Role::Success),
    ("control::DEPLOYED", control::DEPLOYED, Role::StatusOn),
    ("control::AMBER", control::AMBER, Role::Warning),
    ("control::AMBER_FILL", control::AMBER_FILL, Role::WarningFill),
    ("control::AMBER_EDGE", control::AMBER_EDGE, Role::WarningEdge),
    ("control::WARN", control::WARN, Role::WarningText),
    ("control::WARN_EDGE", control::WARN_EDGE, Role::WarningLine),
    ("control::CAUTION", control::CAUTION, Role::Caution),
    ("control::CAUTION_FILL", control::CAUTION_FILL, Role::CautionFill),
    ("control::CAUTION_EDGE", control::CAUTION_EDGE, Role::CautionEdge),
    ("control::ORANGE", control::ORANGE, Role::Attention),
    ("control::VARIABLE_ORANGE", control::VARIABLE_ORANGE, Role::Variable),
    ("control::EDITOR_FIELD_BORDER", control::EDITOR_FIELD_BORDER, Role::PanelFieldEdge),
    ("control::EDITOR_CARD_BORDER", control::EDITOR_CARD_BORDER, Role::PanelCardEdge),
    ("control::EDITOR_CARD_FILL", control::EDITOR_CARD_FILL, Role::PanelCardFill),
    ("control::EDITOR_SWITCH_OFF", control::EDITOR_SWITCH_OFF, Role::PanelSwitchOff),
    ("control::ADD_DISABLED", control::ADD_DISABLED, Role::PanelAddDisabled),
    ("control::ADD_EDGE", control::ADD_EDGE, Role::PanelAddEdge),
    ("button::languages disabled fill", Color32::from_rgb(0x2A, 0x26, 0x79), Role::ButtonDisabledFill),
    ("button::languages disabled text", Color32::from_rgb(0x8E, 0x8A, 0xC4), Role::ButtonDisabledText),
    ("button::web deployment hover", Color32::from_rgb(0x3B, 0x2C, 0xAA), Role::ButtonPressed),
    ("button::walkthroughs hover", Color32::from_rgb(0x55, 0x45, 0xF0), Role::ButtonHoverBright),
    ("button::walkthroughs disabled fill", Color32::from_rgb(0x2B, 0x26, 0x6E), Role::ButtonDisabledFillDim),
    ("button::walkthroughs disabled text", Color32::from_rgb(0x8C, 0x88, 0xB5), Role::ButtonDisabledTextDim),
    ("button::walkthroughs outlined disabled text", Color32::from_rgb(0x5C, 0x63, 0x6B), Role::TextFaint),
    ("button::icon danger fill", Color32::from_rgb(0x3A, 0x22, 0x24), Role::IconDangerFill),
    ("button::icon fill", Color32::from_rgb(0x24, 0x28, 0x2E), Role::IconFill),
    ("button::icon hover text", Color32::from_rgb(0xDB, 0xDD, 0xE0), Role::IconHoverText),
    ("button::dependencies danger fill", Color32::from_rgb(0x2E, 0x1C, 0x1F), Role::IconDangerFillDim),
    ("button::dependencies danger", Color32::from_rgb(0xE5, 0x48, 0x4D), Role::IconDanger),
    ("button::segment edge", Color32::from_rgb(0x1C, 0x1F, 0x24), Role::FormSegmentEdge),
    ("card::info fill", Color32::from_rgb(0x1B, 0x1B, 0x2A), Role::NoticeInfoFill),
    ("card::info edge", Color32::from_rgb(0x2F, 0x2C, 0x5C), Role::NoticeInfoEdge),
    ("card::accent fill", Color32::from_rgb(0x1B, 0x1D, 0x27), Role::NoticeAccentFill),
    ("card::accent edge", Color32::from_rgb(0x28, 0x28, 0x40), Role::NoticeAccentEdge),
    ("card::accent edge strong", Color32::from_rgb(0x33, 0x33, 0x5A), Role::NoticeAccentEdgeStrong),
    ("card::accent text", Color32::from_rgb(0x7F, 0x74, 0xF9), Role::NoticeAccentText),
    ("card::accent text alt", Color32::from_rgb(0x80, 0x74, 0xF9), Role::NoticeAccentTextAlt),
    ("field::filled", Color32::from_rgb(0x12, 0x14, 0x15), Role::FieldFillDeep),
    ("select::mobile deployment hover", Color32::from_rgb(0x20, 0x23, 0x28), Role::FormSelectHover),
    ("select::shadow", Color32::from_black_alpha(80), Role::Shadow),
    ("tooltip::shadow", Color32::from_black_alpha(90), Role::ShadowTip),
    ("switch::disabled knob", Color32::from_gray(170), Role::SwitchKnobDisabled),
    ("switch::locked on", Color32::from_rgb(0x2A, 0x26, 0x77), Role::SwitchOnLocked),
    ("switch::locked knob", Color32::from_rgb(0x80, 0x81, 0x83), Role::SwitchKnobLocked),
    ("switch::checkbox edge", Color32::from_rgb(0x4A, 0x50, 0x58), Role::CheckboxEdge),
    ("toast::edge", Color32::from_rgb(0x3A, 0x3E, 0x45), Role::ToastEdge),
    ("toast::check", Color32::from_rgb(0x39, 0xD2, 0xC0), Role::ToastCheck),
    ("backdrop::veil", Color32::from_rgba_unmultiplied_const(0x15, 0x18, 0x1A, 225), Role::Veil),
    ("color_picker::swatch edge", Color32::from_rgb(0x33, 0x38, 0x3E), Role::SwatchEdge),
    ("color_picker::swatch base", Color32::WHITE, Role::SwatchBase),
    ("color_picker::check", Color32::from_gray(0xD6), Role::SwatchCheck),
    ("color_picker::rail", Color32::from_gray(0xB4), Role::SwatchRail),
    ("color_picker::rail check", Color32::from_gray(0xA2), Role::SwatchRailCheck),
    ("color_picker::empty knob", Color32::from_gray(0xC8), Role::SwatchKnobEmpty),
    ("color_picker::picked", Color32::from_rgb(0x6A, 0x5F, 0xF0), Role::PickerCheck),
    ("knob", Color32::WHITE, Role::Knob),
    ("accent text", Color32::WHITE, Role::AccentText),
    ("widget::fill", Color32::from_gray(27), Role::WidgetFill),
    ("widget::text", Color32::from_gray(140), Role::WidgetText),
    ("widget::inactive text", Color32::from_gray(180), Role::WidgetInactiveText),
    ("widget::hover fill", Color32::from_gray(70), Role::WidgetHoverFill),
    ("widget::hover edge", Color32::from_gray(150), Role::WidgetHoverEdge),
    ("widget::hover text", Color32::from_gray(240), Role::WidgetHoverText),
    ("widget::active fill", Color32::from_gray(55), Role::WidgetActiveFill),
    ("widget::active text", Color32::WHITE, Role::WidgetActiveText),
    ("widget::open fill", Color32::from_gray(45), Role::WidgetOpenFill),
    ("widget::open edge", Color32::from_gray(60), Role::WidgetOpenEdge),
    ("widget::open text", Color32::from_gray(210), Role::WidgetOpenText),
    ("widget::selection edge", Color32::from_rgb(192, 222, 255), Role::SelectionEdge),
    ("shell::studio switch", Color32::from_rgb(0x85, 0x75, 0xFF), Role::StudioSwitchOn),
    ("shell::brand dot", Color32::from_rgb(0x67, 0xe8, 0xf9), Role::BrandMarkDot),
    ("shell::brand hover", Color32::WHITE, Role::BrandMarkHover),
    ("shell::studio build", chrome::ACCENT, Role::StudioBuild),
    ("shell::studio design", chrome::ACCENT, Role::StudioDesign),
    ("shell::studio screen", chrome::ACCENT, Role::StudioScreen),
    ("design::title selection dark", Color32::from_rgb(0x6A, 0x5C, 0xF5), Role::AccentLabel),
    ("design::checker", Color32::from_gray(0xD9), Role::Checker),
    ("design::component", Color32::from_rgb(0xC2, 0x6C, 0xA7), Role::DesignComponent),
    ("design::drop fill", Color32::from_rgb(0xC6, 0xDA, 0xF9), Role::DesignDropFill),
    ("design::drop edge", Color32::from_rgb(0x6C, 0xA2, 0xF8), Role::DesignDropEdge),
    ("design::marquee edge", Color32::from_rgb(0x75, 0xA8, 0xF6), Role::DesignMarqueeEdge),
    ("design::title moving", Color32::from_rgb(0xE0, 0xE0, 0xEE), Role::DesignTitleMoving),
    ("design::variant chip", Color32::from_gray(50), Role::DesignVariantChip),
    ("design::badge", Color32::from_gray(70), Role::DesignBadge),
    ("design::skeleton card", Color32::from_gray(0x24), Role::DesignSkeletonCard),
    ("design::skeleton block", Color32::from_gray(0x3A), Role::DesignSkeletonBlock),
    ("design::skeleton label", Color32::from_gray(0x55), Role::DesignSkeletonLabel),
    ("design::regenerate edge", Color32::from_rgb(0x4F, 0x46, 0xE5), Role::DesignRegenerateEdge),
    ("design::regenerate pill", Color32::from_rgba_unmultiplied_const(0x18, 0x18, 0x1B, 235), Role::DesignRegeneratePill),
    ("design::first group", Color32::from_rgb(0x43, 0xA0, 0x47), Role::DesignGroupFirst),
    ("design::error", Color32::from_rgb(0xB0, 0x30, 0x30), Role::DesignError),
    ("design::error fill", Color32::from_rgba_unmultiplied_const(255, 255, 255, 230), Role::DesignErrorFill),
    ("design::soft shadow", Color32::from_black_alpha(30), Role::DesignShadowSoft),
    ("design::shadow", Color32::from_black_alpha(40), Role::DesignShadow),
    ("design::card skeleton", Color32::from_rgb(0xF6, 0xF6, 0xF6), Role::DesignCardSkeleton),
    ("design::card skeleton pulse", Color32::from_gray(0xE2), Role::DesignCardSkeletonPulse),
    ("design::frost", Color32::from_rgba_unmultiplied_const(0xFA, 0xFA, 0xFA, 232), Role::DesignFrost),
    ("design::frost edge", Color32::from_rgba_unmultiplied_const(0xFF, 0xFF, 0xFF, 200), Role::DesignFrostEdge),
    ("design::frost text", Color32::from_rgb(0x1A, 0x1A, 0x1C), Role::DesignFrostText),
    ("design::frost icon", Color32::from_rgb(0x55, 0x55, 0x58), Role::DesignFrostIcon),
    ("design::frost hover", Color32::from_black_alpha(14), Role::DesignFrostHover),
    ("design::frost row", Color32::from_black_alpha(12), Role::DesignFrostRow),
    ("design::agent connected", Color32::from_rgb(0x22, 0xA5, 0x59), Role::DesignAgentConnected),
    ("design::agent signed out", Color32::from_rgb(0xE0, 0x9A, 0x1A), Role::DesignAgentSignedOut),
    ("design::agent idle", Color32::from_rgb(0xB0, 0xB0, 0xB4), Role::DesignAgentIdle),
    ("design::agent stop", Color32::from_rgb(0xD0, 0x40, 0x40), Role::DesignAgentStop),
    ("design::knob edge", Color32::from_black_alpha(90), Role::DesignKnobEdge),
    ("design::brand inner", Color32::from_rgba_premultiplied(200, 200, 200, 200), Role::DesignBrandInner),
    ("screen::remove", Color32::from_rgb(255, 69, 58), Role::ScreenRemove),
    ("screen::shadow", Color32::from_black_alpha(100), Role::ScreenShadow),
    ("screen::done", Color32::from_rgb(48, 209, 88), Role::ScreenDone),
    ("screen::card shadow", Color32::from_black_alpha(128), Role::ScreenShadowCard),
    ("screen::backdrop", Color32::from_black_alpha(179), Role::ScreenBackdrop),
    ("screen::about", Color32::from_rgb(102, 126, 234), Role::ScreenAbout),
    ("screen::warning", Color32::from_rgb(255, 159, 10), Role::ScreenWarning),
    ("screen::translate", Color32::from_rgb(118, 75, 162), Role::ScreenTranslate),
    ("screen::translate titles", Color32::from_rgb(255, 165, 0), Role::ScreenTranslateTitles),
    ("screen::crop shade", Color32::from_black_alpha(140), Role::ScreenCropShade),
    ("screen::crop", Color32::from_rgb(10, 132, 255), Role::ScreenCrop),
    ("legacy::build::RED", build::RED, Role::BuildStudioRed),
    ("legacy::build::YELLOW", build::YELLOW, Role::BuildStudioYellow),
    ("build::studio.text.bright", Color32::from_rgb(0xFF, 0xFF, 0xFF), Role::BuildStudioTextBright),
    ("build::studio.selected.fill", Color32::from_rgb(0x26, 0x22, 0x4A), Role::BuildStudioSelectedFill),
    ("build::studio.chip.on", Color32::from_rgb(0x22, 0x20, 0x3A), Role::BuildStudioChipOn),
    ("build::studio.well", Color32::from_rgb(0x12, 0x13, 0x16), Role::BuildStudioWell),
    ("build::studio.split", Color32::from_rgba_premultiplied(70, 70, 70, 70), Role::BuildStudioSplit),
    ("build::studio.menu.fill", Color32::from_rgb(0x15, 0x18, 0x1B), Role::BuildStudioMenuFill),
    ("build::studio.menu.edge", Color32::from_rgb(0x23, 0x26, 0x2C), Role::BuildStudioMenuEdge),
    ("build::studio.device.on", Color32::from_rgb(0x24, 0x21, 0x4A), Role::BuildStudioDeviceOn),
    ("build::studio.check.edge", Color32::from_rgb(0x4A, 0x4F, 0x57), Role::BuildStudioCheckEdge),
    ("build::studio.mark", Color32::from_rgb(0xF2, 0x9B, 0x4B), Role::BuildStudioMark),
    ("build::studio.code.plain", Color32::from_rgb(0xD4, 0xD6, 0xDC), Role::BuildStudioCodePlain),
    ("build::studio.code.keyword", Color32::from_rgb(0xC6, 0x92, 0xF5), Role::BuildStudioCodeKeyword),
    ("build::studio.code.string", Color32::from_rgb(0x9C, 0xD6, 0x8A), Role::BuildStudioCodeString),
    ("build::studio.code.number", Color32::from_rgb(0xF2, 0xB8, 0x6B), Role::BuildStudioCodeNumber),
    ("build::studio.code.comment", Color32::from_rgb(0x6B, 0x70, 0x78), Role::BuildStudioCodeComment),
    ("build::studio.code.type", Color32::from_rgb(0x6C, 0xC6, 0xF0), Role::BuildStudioCodeType),
    ("build::studio.toast.warning.edge", Color32::from_rgb(0x5D, 0x4A, 0x2D), Role::BuildStudioToastWarningEdge),
    ("build::studio.toast.error.edge", Color32::from_rgb(0x2D, 0x25, 0x2A), Role::BuildStudioToastErrorEdge),
    ("build::studio.toast.body", Color32::from_rgb(0xB9, 0xBE, 0xC4), Role::BuildStudioToastBody),
    ("build::studio.toast.warning", Color32::from_rgb(0xEB, 0x8A, 0x22), Role::BuildStudioToastWarning),
    ("build::studio.toast.docs", Color32::from_rgb(0x2A, 0x24, 0x19), Role::BuildStudioToastDocs),
    ("build::studio.toast.docs.hover", Color32::from_rgb(0x3A, 0x30, 0x1E), Role::BuildStudioToastDocsHover),
    ("build::studio.toast.docs.text", Color32::from_rgb(0xEC, 0x8B, 0x22), Role::BuildStudioToastDocsText),
    ("build::studio.toast.error", Color32::from_rgb(0xD0, 0x4B, 0x3C), Role::BuildStudioToastError),
    ("build::action.else", Color32::from_rgb(0xF2, 0xA6, 0x3B), Role::BuildActionElse),
    ("build::action.card", Color32::from_rgb(0x1C, 0x1D, 0x22), Role::BuildActionCard),
    ("build::action.card.hover", Color32::from_rgb(0x26, 0x28, 0x2E), Role::BuildActionCardHover),
    ("build::action.card.selected", Color32::from_rgb(0x8B, 0x84, 0xF7), Role::BuildActionCardSelected),
    ("build::action.detail", Color32::from_rgb(0xF2, 0x8C, 0x38), Role::BuildActionDetail),
    ("build::action.line", Color32::from_rgb(0x4A, 0x4D, 0x55), Role::BuildActionLine),
    ("build::action.loop", Color32::from_rgb(0x6A, 0x9C, 0xF6), Role::BuildActionLoop),
    ("build::action.dot", Color32::from_rgb(0x2A, 0x2C, 0x32), Role::BuildActionDot),
    ("build::action.trigger.edge", Color32::from_rgb(0x3A, 0x33, 0x7A), Role::BuildActionTriggerEdge),
    ("build::ai.home.fill", Color32::from_rgb(0x20, 0x1D, 0x36), Role::BuildAiHomeFill),
    ("build::ai.home.edge", Color32::from_rgb(0x44, 0x3A, 0x73), Role::BuildAiHomeEdge),
    ("build::ai.progress.backdrop", Color32::from_black_alpha(210), Role::BuildAiProgressBackdrop),
    ("build::ai.progress.fill", Color32::from_rgb(0x19, 0x18, 0x26), Role::BuildAiProgressFill),
    ("build::ai.progress.edge", Color32::from_rgb(0x45, 0x3A, 0x68), Role::BuildAiProgressEdge),
    ("build::ai.progress.card", Color32::from_rgb(0x21, 0x1F, 0x31), Role::BuildAiProgressCard),
    ("build::ai.progress.pulse", Color32::from_rgb(0x7C, 0x5C, 0xFF), Role::BuildAiProgressPulse),
    ("build::ai.progress.phone", Color32::from_rgb(0x25, 0x20, 0x3D), Role::BuildAiProgressPhone),
    ("build::ai.progress.header", Color32::from_rgb(0x4D, 0x35, 0x8A), Role::BuildAiProgressHeader),
    ("build::ai.progress.line", Color32::from_rgb(0x56, 0x48, 0x7A), Role::BuildAiProgressLine),
    ("build::ai.progress.ring", Color32::from_rgb(0xAD, 0x8F, 0xFF), Role::BuildAiProgressRing),
    ("build::ai.progress.tile", Color32::from_rgb(0x2C, 0x23, 0x46), Role::BuildAiProgressTile),
    ("build::ai.progress.tile.edge", Color32::from_rgb(0x63, 0x4B, 0x98), Role::BuildAiProgressTileEdge),
    ("build::ai.status.fill", Color32::from_rgb(0x20, 0x25, 0x2A), Role::BuildAiStatusFill),
    ("build::ai.status.edge", Color32::from_rgb(0x2B, 0x32, 0x3A), Role::BuildAiStatusEdge),
    ("build::ai.user", Color32::from_rgb(0x2A, 0x26, 0x55), Role::BuildAiUser),
    ("build::ai.error", Color32::from_rgb(0x3A, 0x18, 0x1C), Role::BuildAiError),
    ("build::ai.blocked", Color32::from_rgb(0x3A, 0x30, 0x14), Role::BuildAiBlocked),
    ("build::ai.permission", Color32::from_rgb(0x2E, 0x28, 0x12), Role::BuildAiPermission),
    ("build::run.error.fill", Color32::from_rgb(0x23, 0x18, 0x19), Role::BuildRunErrorFill),
    ("build::run.warning.fill", Color32::from_rgb(0x2A, 0x1E, 0x14), Role::BuildRunWarningFill),
    ("build::run.console", Color32::from_rgb(0x0B, 0x0C, 0x0E), Role::BuildRunConsole),
    ("build::run.console.text", Color32::from_rgb(0xC8, 0xCA, 0xD0), Role::BuildRunConsoleText),
    ("build::run.xcode", Color32::from_rgb(0x1C, 0x6E, 0xD8), Role::BuildRunXcode),
    ("build::run.notice", Color32::from_rgb(0x1E, 0x22, 0x3A), Role::BuildRunNotice),
    ("build::run.backend.muted", Color32::from_rgb(0x95, 0xA1, 0xAC), Role::BuildRunBackendMuted),
    ("build::run.backend.fill", Color32::from_rgb(0x1E, 0x29, 0x3B), Role::BuildRunBackendFill),
    ("build::run.backend.warning", Color32::from_rgb(0xF9, 0xCF, 0x58), Role::BuildRunBackendWarning),
    ("build::media.veil", Color32::from_black_alpha(150), Role::BuildMediaVeil),
];

pub const LIGHT_PAIRS: &[(&str, Color32, Role)] = &[
    ("design::title selection light", chrome::ACCENT, Role::AccentLabel),
    ("design::variant chip light", Color32::from_gray(222), Role::DesignVariantChip),
    ("design::skeleton card light", Color32::from_gray(0xFC), Role::DesignSkeletonCard),
    ("design::skeleton block light", Color32::from_gray(0xE3), Role::DesignSkeletonBlock),
    ("design::skeleton label light", Color32::from_gray(0xCE), Role::DesignSkeletonLabel),
    ("screen::card shadow light", Color32::from_black_alpha(38), Role::ScreenShadowCard),
    ("screen::backdrop light", Color32::from_black_alpha(102), Role::ScreenBackdrop),
    ("build::text bright light", Color32::from_rgb(0x07, 0x0E, 0x13), Role::BuildStudioTextBright),
    ("build::media veil light", Color32::from_black_alpha(150), Role::BuildMediaVeil),
];

pub const LIGHT_OWN: &[Role] = &[Role::SegmentChip, Role::SegmentChipPlain, Role::Shadow, Role::ShadowTip, Role::Backdrop,
    Role::AccentLabel, Role::Checker, Role::DesignTitleMoving, Role::DesignVariantChip, Role::DesignBadge, Role::DesignSkeletonCard, Role::DesignSkeletonBlock, Role::DesignSkeletonLabel, Role::DesignRegeneratePill, Role::DesignShadowSoft, Role::DesignShadow, Role::DesignCardSkeleton, Role::DesignCardSkeletonPulse, Role::DesignFrostText, Role::DesignFrostIcon, Role::DesignFrostHover, Role::DesignFrostRow, Role::DesignAgentIdle, Role::DesignKnobEdge, Role::ScreenShadow, Role::ScreenShadowCard, Role::ScreenBackdrop, Role::ScreenCropShade,
    Role::BuildStudioTextBright, Role::BuildMediaVeil,
];
