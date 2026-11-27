pub mod app {
    use crate::core::project_setting::{Flag, Text};
    pub const ANDROID_NAME: Text = Text::new("app.android_name", "");
    pub const ANDROID_PACKAGE: Text = Text::new("app.android_package", "");
    pub const COMPONENT_PREVIEW: Flag = Flag::new("app.component_preview", true);
    pub const DESCRIPTION: Text = Text::new("app.description", "");
    pub const DISPLAY_NAME: Text = Text::new("app.display_name", "");
    pub const IOS_BUNDLE: Text = Text::new("app.ios_bundle", "");
    pub const IOS_NAME: Text = Text::new("app.ios_name", "");
    pub const LOGGED_IN_PAGE: Text = Text::new("app.logged_in_page", "");
    pub const ORIENTATION: Text = Text::new("app.orientation", "None");
    pub const PACKAGE_ID: Text = Text::new("app.package_id", "");
    pub const PIN_VERSION: Flag = Flag::new("app.pin_version", false);
    pub const PINNED_VERSION: Text = Text::new("app.pinned_version", "current");
    pub const PLATFORM_NAMES: Flag = Flag::new("app.platform_names", false);
    pub const ROUTING: Flag = Flag::new("app.routing", true);
    pub const TEXT_SELECTION: Flag = Flag::new("app.text_selection", false);
}

pub mod appbar {
    use crate::core::project_setting::{Flag, Json, Number, Text};
    pub const PREFIX: &str = "appbar.";
    pub const BACK: Text = Text::new("appbar.back", "Arrow");
    pub const BACK_ICON: Text = Text::new("appbar.back_icon", "");
    pub const BACKGROUND: Text = Text::new("appbar.background", "");
    pub const CENTER_TITLE: Flag = Flag::new("appbar.center_title", false);
    pub const ELEVATION: Number = Number::new("appbar.elevation", "");
    pub const FONT_FAMILY: Text = Text::new("appbar.font_family", "");
    pub const HEIGHT: Number = Number::new("appbar.height", "");
    pub const HEIGHT_PCT: Text = Text::new("appbar.height_pct", "");
    pub const HEIGHT_UNIT: Text = Text::new("appbar.height_unit", "PX");
    pub const ICON_COLOR: Text = Text::new("appbar.icon_color", "");
    pub const ICON_SIZE: Text = Text::new("appbar.icon_size", "");
    pub const SHOW: Flag = Flag::new("appbar.show", true);
    pub const TEXT_STYLE: Text = Text::new("appbar.text_style", "");
    pub const TITLE_COLOR: Text = Text::new("appbar.title_color", "");
    pub const TITLE_SIZE: Number = Number::new("appbar.title_size", "");
    pub const TYPE: Text = Text::new("appbar.type", "");
    pub const VISIBILITY: Json = Json::new("appbar.visibility", "");
}

pub mod assets {
    use crate::core::project_setting::{Flag, Number, Text};
    pub const PREFIX: &str = "assets.";
    pub const ADAPTIVE_BACKGROUND: Text = Text::new("assets.adaptive_background", "");
    pub const ADAPTIVE_BACKGROUND_IMAGE: Text = Text::new("assets.adaptive_background_image", "");
    pub const ADAPTIVE_BACKGROUND_TYPE: Text = Text::new("assets.adaptive_background_type", "");
    pub const ADAPTIVE_ICON: Text = Text::new("assets.adaptive_icon", "");
    pub const ERROR_IMAGE: Text = Text::new("assets.error_image", "");
    pub const FAVICON: Text = Text::new("assets.favicon", "");
    pub const LAUNCHER_ICON: Text = Text::new("assets.launcher_icon", "");
    pub const LOADING_COLOR: Text = Text::new("assets.loading_color", "#4B39EF");
    pub const LOADING_IMAGE: Text = Text::new("assets.loading_image", "");
    pub const LOADING_INDICATOR: Text = Text::new("assets.loading_indicator", "Circular");
    pub const LOADING_SIZE: Number = Number::new("assets.loading_size", "40");
    pub const LOADING_THEME_COLOR: Text = Text::new("assets.loading_theme_color", "");
    pub const PRELOADING_COLOR: Text = Text::new("assets.preloading_color", "");
    pub const SPLASH_COLOR: Text = Text::new("assets.splash_color", "");
    pub const SPLASH_DARK: Flag = Flag::new("assets.splash_dark", false);
    pub const SPLASH_DARK_IMAGE: Text = Text::new("assets.splash_dark_image", "");
    pub const SPLASH_DURATION: Number = Number::new("assets.splash_duration", "");
    pub const SPLASH_FIT: Text = Text::new("assets.splash_fit", "Cover");
    pub const SPLASH_HEIGHT: Number = Number::new("assets.splash_height", "200");
    pub const SPLASH_HEIGHT_PCT: Text = Text::new("assets.splash_height_pct", "");
    pub const SPLASH_HEIGHT_UNIT: Text = Text::new("assets.splash_height_unit", "");
    pub const SPLASH_IMAGE: Text = Text::new("assets.splash_image", "");
    pub const SPLASH_WIDTH: Number = Number::new("assets.splash_width", "200");
    pub const SPLASH_WIDTH_PCT: Text = Text::new("assets.splash_width_pct", "");
    pub const SPLASH_WIDTH_UNIT: Text = Text::new("assets.splash_width_unit", "");
}

pub mod display {
    use crate::core::project_setting::{Flag, Text};
    pub const LIMIT_TEXT_SCALE: Flag = Flag::new("display.limit_text_scale", false);
    pub const MAX_TEXT_SCALE_FACTOR: Text = Text::new("display.max_text_scale_factor", "");
    pub const MIN_TEXT_SCALE: Text = Text::new("display.min_text_scale", "");
    pub const PERSIST_TEXT_SCALE: Flag = Flag::new("display.persist_text_scale", false);
    pub const STATUS_BAR: Flag = Flag::new("display.status_bar", true);
}

pub mod download {
    use crate::core::project_setting::Flag;
    pub const DART_FIX: Flag = Flag::new("download.dart_fix", false);
    pub const UNUSED_ASSETS: Flag = Flag::new("download.unused_assets", false);
}

pub mod navbar {
    use crate::core::project_setting::{Flag, Json, Number, Text};
    pub const PREFIX: &str = "navbar.";
    pub const ALIGNMENT: Text = Text::new("navbar.alignment", "Start");
    pub const ANIMATION_MS: Text = Text::new("navbar.animation_ms", "");
    pub const BACKGROUND: Text = Text::new("navbar.background", "");
    pub const BORDER: Text = Text::new("navbar.border", "#EEEEEE");
    pub const BORDER_WIDTH: Text = Text::new("navbar.border_width", "");
    pub const BUTTON_MARGIN: Text = Text::new("navbar.button_margin", "");
    pub const BUTTON_PADDING: Text = Text::new("navbar.button_padding", "");
    pub const BUTTON_RADIUS: Text = Text::new("navbar.button_radius", "");
    pub const COMPONENT: Text = Text::new("navbar.component", "");
    pub const COMPONENT_BACKGROUND: Text = Text::new("navbar.component_background", "");
    pub const COMPONENT_MARGIN: Text = Text::new("navbar.component_margin", "");
    pub const COMPONENT_PADDING: Text = Text::new("navbar.component_padding", "");
    pub const COMPONENT_RADIUS: Text = Text::new("navbar.component_radius", "");
    pub const ELEVATION: Number = Number::new("navbar.elevation", "0");
    pub const GAP: Text = Text::new("navbar.gap", "");
    pub const HAPTIC: Flag = Flag::new("navbar.haptic", false);
    pub const HEIGHT: Number = Number::new("navbar.height", "60");
    pub const ICON_SIZE: Number = Number::new("navbar.icon_size", "24");
    pub const INDICATOR: Text = Text::new("navbar.indicator", "#E8E4FF");
    pub const LABEL_SIZE: Number = Number::new("navbar.label_size", "12");
    pub const LABELS: Flag = Flag::new("navbar.labels", false);
    pub const LABELS_SELECTED: Flag = Flag::new("navbar.labels_selected", false);
    pub const LABELS_UNSELECTED: Flag = Flag::new("navbar.labels_unselected", false);
    pub const MARGIN: Text = Text::new("navbar.margin", "12,5");
    pub const ORDER: Json = Json::new("navbar.order", "[]");
    pub const RADIUS: Text = Text::new("navbar.radius", "");
    pub const SAFE_AREA: Flag = Flag::new("navbar.safe_area", true);
    pub const SELECTED: Text = Text::new("navbar.selected", "");
    pub const STYLE: Text = Text::new("navbar.style", "Flutter Default Nav Bar");
    pub const UNSELECTED: Text = Text::new("navbar.unselected", "");
    pub const UNSELECTED_BORDER: Flag = Flag::new("navbar.unselected_border", true);
    pub const VISIBILITY: Json = Json::new("navbar.visibility", "");
    pub const WIDTH: Text = Text::new("navbar.width", "");
    pub const WIDTH_PCT: Text = Text::new("navbar.width_pct", "");
    pub const WIDTH_UNIT: Text = Text::new("navbar.width_unit", "PX");
}

pub mod routing {
    use crate::core::project_setting::{Flag, Number, Text};
    pub const AUTH_DEFAULT: Flag = Flag::new("routing.auth_default", false);
    pub const CUSTOM_OBSERVERS: Text = Text::new("routing.custom_observers", "");
    pub const CUSTOM_SCHEME: Flag = Flag::new("routing.custom_scheme", false);
    pub const CUSTOM_SCHEME_VALUE: Text = Text::new("routing.custom_scheme_value", "");
    pub const DISABLE_DEEPLINKING: Flag = Flag::new("routing.disable_deeplinking", false);
    pub const HOST: Text = Text::new("routing.host", "");
    pub const OBSERVERS: Flag = Flag::new("routing.observers", false);
    pub const OVERRIDE_TRANSITION: Flag = Flag::new("routing.override_transition", false);
    pub const SCHEME: Text = Text::new("routing.scheme", "");
    pub const SUBROUTES_ROOT: Flag = Flag::new("routing.subroutes_root", false);
    pub const TRANSITION: Text = Text::new("routing.transition", "Default");
    pub const TRANSITION_MS: Number = Number::new("routing.transition_ms", "300");
}

pub mod walk {
    use crate::core::project_setting::{Flag, Json, Rows};
    pub const ENABLED: Flag = Flag::new("walk.enabled", false);
    pub const LIST: Rows = Rows::new("walk.list");
    pub const SKIP: Flag = Flag::new("walk.skip", true);
    pub const TOURS: Json = Json::new("walk.tours", "");
}

pub mod theme {
    use crate::core::project_setting::{Flag, Json, Rows, Text};
    pub const CUSTOM_FONTS: Rows = Rows::new("theme.custom_fonts");
    pub const DIMENSIONS: Rows = Rows::new("theme.dimensions");
    pub const ICON_FONTS: Json = Json::new("theme.icon_fonts", "{}");
    pub const ICONS: Rows = Rows::new("theme.icons");
    pub const LEGACY_DATE_PICKER: Flag = Flag::new("theme.legacy_date_picker", false);
    pub const MATERIAL3: Flag = Flag::new("theme.material3", false);
    pub const RADII: Rows = Rows::new("theme.radii");
    pub const REFRESH_BACKGROUND: Text = Text::new("theme.refresh.background", "");
    pub const REFRESH_COLOR: Text = Text::new("theme.refresh.color", "");
    pub const REFRESH_STROKE: Text = Text::new("theme.refresh.stroke", "");
    pub const SCROLLBAR_ALWAYS: Flag = Flag::new("theme.scrollbar.always", false);
    pub const SCROLLBAR_CROSS_MARGIN: Text = Text::new("theme.scrollbar.cross_margin", "");
    pub const SCROLLBAR_HORIZONTAL: Flag = Flag::new("theme.scrollbar.horizontal", false);
    pub const SCROLLBAR_INTERACTIVE: Flag = Flag::new("theme.scrollbar.interactive", false);
    pub const SCROLLBAR_MAIN_MARGIN: Text = Text::new("theme.scrollbar.main_margin", "");
    pub const SCROLLBAR_MIN_THUMB: Text = Text::new("theme.scrollbar.min_thumb", "");
    pub const SCROLLBAR_RADIUS: Text = Text::new("theme.scrollbar.radius", "");
    pub const SCROLLBAR_THICKNESS: Text = Text::new("theme.scrollbar.thickness", "");
    pub const SCROLLBAR_THUMB: Text = Text::new("theme.scrollbar.thumb", "");
    pub const SHADOWS: Rows = Rows::new("theme.shadows");
    pub const SPACING: Rows = Rows::new("theme.spacing");
    pub const TEXT_FONTS: Json = Json::new("theme.text_fonts", "{}");
    pub const PREFIX: &str = "theme.";
    pub fn scrollbar(name: &str) -> Text { Text::of(format!("theme.scrollbar.{name}"), "") }
    pub fn widget_radius(kind: &str) -> Text { Text::of(format!("theme.widget.{kind}.radius"), "") }
    pub fn widget_background(kind: &str) -> Text { Text::of(format!("theme.widget.{kind}.background"), "") }
}

pub mod colors {
    use crate::core::project_setting::Text;
    pub const RECENT: Text = Text::new("colors.recent", "");
}

pub mod draft {
    use crate::core::project_setting::Text;
    pub fn page_color(key: &str) -> Text { Text::of(format!("__page_color.{key}"), "") }
    pub fn walk_overlay(id: impl std::fmt::Display) -> Text { Text::of(format!("walk.draft.overlay.{id}"), "") }
}

pub mod a11y {
    use crate::core::project_setting::Flag;
    pub const SEMANTIC_WARNINGS: Flag = Flag::new("a11y.semantic_warnings", false);
}

pub mod editor {
    use crate::core::project_setting::Text;
    pub const RECENT_COLORS: Text = Text::new("editor.recent_colors", "");
}

pub mod design {
    use crate::core::project_setting::Text;
    pub fn reference_size(page: impl std::fmt::Display) -> Text { Text::of(format!("design.reference_size.{page}"), "") }
}
