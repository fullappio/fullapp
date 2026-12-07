pub use crate::core::model::formats::OLD_CODE_STYLE_SETTING;

macro_rules! names {
    ($( $(#[$doc:meta])* $field:ident ),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Names {
            $( $(#[$doc])* pub $field: &'static str, )*
        }

        impl Names {
            #[cfg_attr(not(test), allow(dead_code))]
            pub const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];

            pub fn get(&self, field: &str) -> Option<&'static str> {
                match field {
                    $( stringify!($field) => Some(self.$field), )*
                    _ => None,
                }
            }
        }
    };
}

names! {

    app_state,
    theme,
    localizations,
    localizations_delegate,
    material_delegate,
    cupertino_delegate,
    widgets_delegate,
    app_constants,
    custom_icons,
    dev_environment,
    app_event,
    app_event_scope,
    app_event_service,
    variable_services_class,
    variable_services,
    variable_route_observer,
    route_observer,
    api,
    api_response,
    uploaded_file,
    library_values,
    place,
    ai_agent,
    ai_agents,
    chat_manager,
    enum_extensions,
    enum_list_extensions,
    map_without_nulls,
    scroll_direction,
    scroll_direction_getter,
    scroll_direction_from_flutter,
    backend_query,
    table_source,
    flip_effect,

    button,
    button_options,
    icon_button,
    timer,
    timer_controller,
    swipeable_stack,
    swipeable_stack_controller,
    data_table,
    data_table_controller,
    drop_down,
    radio_button,
    choice_chips,
    count_controller,
    button_tab_bar,
    ad_banner,
    expanded_image_view,
    styled_border,
    dash_style,
    video_player,
    audio_player,
    youtube_player,
    web_view,
    calendar,
    google_map,
    place_picker,
    pdf_viewer,
    chat,
    genui_chat,
    native_paywall,
    mux_broadcast,
    embed,
    lottie_animation,
    lottie_controller,
    tooltip_on_focus,
    focus_indicator,
    animated_widget,
    credit_card_form,
    checkbox_group,
    chip_data,
    chip_style,

    lat_lng_of,
    format_date,
    random_int,
    random_double,
    random_string,
    random_color,
    random_name,
    random_image,
    random_date,
    list_item,
    json_field,
    chat_time,
    language_name,
    language_flag,
    language_names,
    language_flags,
    place_of,
    places_error,
    move_google_map,
    google_map_controllers,
    ad_mob_supported,
    ad_mob_initialize,
    animate_tab,
    tab_key,
    tab_keys,
    walkthrough_key,
    walkthrough_keys,
    walkthrough_controllers,
    periodic_timers,
    run_widget_animation,
    clear_query_cache,
    clear_query_cache_named,
    query_request_key,
    query_path,
    query_limit,
    backend_stream,
    backend_refreshes,
    backend_configurations,
    refresh_backend_request,
    firestore_query,
    supabase_query,
    appwrite_query,
    algolia_query,
    algolia_search,
    sqlite_read,
    listen_to_loaded_documents,
    document_references,
    upload_user_id,
    uploaded_file_urls,
    audio_recorder,
    recorded_audio,
    radians_per_degree,

    support_dir,
    util_file,
    theme_file,
    widgets_file,
    button_tab_bar_file,
    data_table_file,
    styled_border_file,
    focusable_action_detector_file,
    expanded_image_view_file,
    chat_manager_file,
    builtin_enums_file,

    page_suffix,
    page_file_suffix,
    component_suffix,
    component_file_suffix,

    private_prefix,
    persist_prefix,
    brightness_define,
    product,
}

impl Names {
    pub const FLUTTERFLOW: Names = Names {
        app_state: "FFAppState",
        theme: "FlutterFlowTheme",
        localizations: "FFLocalizations",
        localizations_delegate: "FFLocalizationsDelegate",
        material_delegate: "FFMaterialDelegate",
        cupertino_delegate: "FFCupertinoDelegate",
        widgets_delegate: "FFWidgetsDelegate",
        app_constants: "FFAppConstants",
        custom_icons: "FFIcons",
        dev_environment: "FFDevEnvironmentValues",
        app_event: "FFAppEvent",
        app_event_scope: "FFAppEventScope",
        app_event_service: "FFAppEventService",
        variable_services_class: "FFVariableServices",
        variable_services: "ffVariableServices",
        variable_route_observer: "FFVariableRouteObserver",
        route_observer: "ffRouteObserver",
        api: "FFApi",
        api_response: "FFApiResponse",
        uploaded_file: "FFUploadedFile",
        library_values: "FFLibraryValues",
        place: "FFPlace",
        ai_agent: "FFAiAgent",
        ai_agents: "ffAiAgents",
        chat_manager: "FFChatManager",
        enum_extensions: "FFEnumExtensions",
        enum_list_extensions: "FFEnumListExtensions",
        map_without_nulls: "FFMapWithoutNulls",
        scroll_direction: "FFScrollDirection",
        scroll_direction_getter: "ffScrollDirection",
        scroll_direction_from_flutter: "FFScrollDirectionFromFlutter",
        backend_query: "FFBackendQuery",
        table_source: "FFTableSource",
        flip_effect: "FFFlipEffect",

        button: "FFButtonWidget",
        button_options: "FFButtonOptions",
        icon_button: "FlutterFlowIconButton",
        timer: "FlutterFlowTimer",
        timer_controller: "FlutterFlowTimerController",
        swipeable_stack: "FFSwipeableStack",
        swipeable_stack_controller: "FFSwipeableStackController",
        data_table: "FlutterFlowDataTable",
        data_table_controller: "FlutterFlowDataTableController",
        drop_down: "FlutterFlowDropDown",
        radio_button: "FlutterFlowRadioButton",
        choice_chips: "FlutterFlowChoiceChips",
        count_controller: "FlutterFlowCountController",
        button_tab_bar: "FlutterFlowButtonTabBar",
        ad_banner: "FlutterFlowAdBanner",
        expanded_image_view: "FlutterFlowExpandedImageView",
        styled_border: "FlutterFlowStyledBorder",
        dash_style: "FlutterFlowDashStyle",
        video_player: "FFVideoPlayer",
        audio_player: "FFAudioPlayer",
        youtube_player: "FFYoutubePlayer",
        web_view: "FFWebView",
        calendar: "FFCalendar",
        google_map: "FFGoogleMap",
        place_picker: "FFPlacePicker",
        pdf_viewer: "FFPdfViewer",
        chat: "FFChat",
        genui_chat: "FFGenUIChat",
        native_paywall: "FFNativePaywall",
        mux_broadcast: "FFMuxBroadcast",
        embed: "FFEmbed",
        lottie_animation: "FFLottieAnimation",
        lottie_controller: "FFLottieController",
        tooltip_on_focus: "FFTooltipOnFocus",
        focus_indicator: "FFFocusIndicator",
        animated_widget: "FFAnimatedWidget",
        credit_card_form: "FFCreditCardForm",
        checkbox_group: "FFCheckboxGroup",
        chip_data: "ChipData",
        chip_style: "ChipStyle",

        lat_lng_of: "ffLatLngOf",
        format_date: "ffFormatDate",
        random_int: "ffRandomInt",
        random_double: "ffRandomDouble",
        random_string: "ffRandomString",
        random_color: "ffRandomColor",
        random_name: "ffRandomName",
        random_image: "ffRandomImage",
        random_date: "ffRandomDate",
        list_item: "ffListItem",
        json_field: "ffJsonField",
        chat_time: "ffChatTime",
        language_name: "ffLanguageName",
        language_flag: "ffLanguageFlag",
        language_names: "ffLanguageNames",
        language_flags: "ffLanguageFlags",
        place_of: "ffPlaceOf",
        places_error: "ffPlacesError",
        move_google_map: "ffMoveGoogleMap",
        google_map_controllers: "ffGoogleMapControllers",
        ad_mob_supported: "ffAdMobSupported",
        ad_mob_initialize: "ffAdMobInitialize",
        animate_tab: "ffAnimateTab",
        tab_key: "ffTabKey",
        tab_keys: "ffTabKeys",
        walkthrough_key: "ffWalkthroughKey",
        walkthrough_keys: "ffWalkthroughKeys",
        walkthrough_controllers: "ffWalkthroughControllers",
        periodic_timers: "ffPeriodicTimers",
        run_widget_animation: "ffRunWidgetAnimation",
        clear_query_cache: "ffClearQueryCache",
        clear_query_cache_named: "ffClearQueryCacheNamed",
        query_request_key: "ffQueryRequestKey",
        query_path: "ffQueryPath",
        query_limit: "ffQueryLimit",
        backend_stream: "ffBackendStream",
        backend_refreshes: "ffBackendRefreshes",
        backend_configurations: "ffBackendConfigurations",
        refresh_backend_request: "ffRefreshBackendRequest",
        firestore_query: "ffFirestoreQuery",
        supabase_query: "ffSupabaseQuery",
        appwrite_query: "ffAppwriteQuery",
        algolia_query: "ffAlgoliaQuery",
        algolia_search: "ffAlgoliaSearch",
        sqlite_read: "ffSqliteRead",
        listen_to_loaded_documents: "ffListenToLoadedDocuments",
        document_references: "ffDocumentReferences",
        upload_user_id: "ffUploadUserId",
        uploaded_file_urls: "ffUploadedFileUrls",
        audio_recorder: "ffAudioRecorder",
        recorded_audio: "ffRecordedAudio",
        radians_per_degree: "ffRadiansPerDegree",

        support_dir: "flutter_flow",
        util_file: "flutter_flow_util.dart",
        theme_file: "flutter_flow_theme.dart",
        widgets_file: "flutter_flow_widgets.dart",
        button_tab_bar_file: "flutter_flow_button_tabbar.dart",
        data_table_file: "flutter_flow_data_table.dart",
        styled_border_file: "flutter_flow_styled_border.dart",
        focusable_action_detector_file: "flutter_flow_focusable_action_detector.dart",
        expanded_image_view_file: "flutter_flow_expanded_image_view.dart",
        chat_manager_file: "flutter_flow_chat_manager.dart",
        builtin_enums_file: "ff_builtin_enums.dart",

        page_suffix: "Widget",
        page_file_suffix: "_widget",
        component_suffix: "Widget",
        component_file_suffix: "_widget",

        private_prefix: "_ff",
        persist_prefix: "ff_",
        brightness_define: "FF_BRIGHTNESS",
        product: "FlutterFlow",
    };

    pub const STANDARD: Names = Names {
        app_state: "AppState",
        theme: "AppTheme",
        localizations: "AppLocalizations",
        localizations_delegate: "AppLocalizationsDelegate",
        material_delegate: "FallbackMaterialLocalizationsDelegate",
        cupertino_delegate: "FallbackCupertinoLocalizationsDelegate",
        widgets_delegate: "FallbackWidgetsLocalizationsDelegate",
        app_constants: "AppConstants",
        custom_icons: "AppIcons",
        dev_environment: "EnvironmentValues",
        app_event: "AppEvent",
        app_event_scope: "AppEventScope",
        app_event_service: "AppEventService",
        variable_services_class: "VariableServices",
        variable_services: "variableServices",
        variable_route_observer: "VariableRouteObserver",
        route_observer: "routeObserver",
        api: "ApiClient",
        api_response: "ApiResponse",
        uploaded_file: "UploadedFile",
        library_values: "LibraryValues",
        place: "Place",
        ai_agent: "AiAgent",
        ai_agents: "aiAgents",
        chat_manager: "ChatManager",
        enum_extensions: "EnumExtensions",
        enum_list_extensions: "EnumListExtensions",
        map_without_nulls: "MapWithoutNulls",
        scroll_direction: "ListScrollDirection",
        scroll_direction_getter: "listScrollDirection",
        scroll_direction_from_flutter: "ListScrollDirectionOf",
        backend_query: "BackendQuery",
        table_source: "FullDataTableSource",
        flip_effect: "FullFlipEffect",

        button: "FullButton",
        button_options: "FullButtonOptions",
        icon_button: "FullIconButton",
        timer: "FullTimer",
        timer_controller: "FullTimerController",
        swipeable_stack: "FullSwipeableStack",
        swipeable_stack_controller: "FullSwipeableStackController",
        data_table: "FullDataTable",
        data_table_controller: "FullDataTableController",
        drop_down: "FullDropDown",
        radio_button: "FullRadioButton",
        choice_chips: "FullChoiceChips",
        count_controller: "FullCountController",
        button_tab_bar: "FullButtonTabBar",
        ad_banner: "FullAdBanner",
        expanded_image_view: "FullExpandedImageView",
        styled_border: "FullStyledBorder",
        dash_style: "FullDashStyle",
        video_player: "FullVideoPlayer",
        audio_player: "FullAudioPlayer",
        youtube_player: "FullYoutubePlayer",
        web_view: "FullWebView",
        calendar: "FullCalendar",
        google_map: "FullGoogleMap",
        place_picker: "FullPlacePicker",
        pdf_viewer: "FullPdfViewer",
        chat: "FullChat",
        genui_chat: "FullGenUIChat",
        native_paywall: "FullNativePaywall",
        mux_broadcast: "FullMuxBroadcast",
        embed: "FullEmbed",
        lottie_animation: "FullLottieAnimation",
        lottie_controller: "FullLottieController",
        tooltip_on_focus: "FullTooltipOnFocus",
        focus_indicator: "FullFocusIndicator",
        animated_widget: "FullAnimatedWidget",
        credit_card_form: "FullCreditCardForm",
        checkbox_group: "FullCheckboxGroup",
        chip_data: "FullChipData",
        chip_style: "FullChipStyle",

        lat_lng_of: "latLngOf",
        format_date: "formatDate",
        random_int: "randomInt",
        random_double: "randomDouble",
        random_string: "randomString",
        random_color: "randomColor",
        random_name: "randomName",
        random_image: "randomImage",
        random_date: "randomDate",
        list_item: "listItem",
        json_field: "jsonField",
        chat_time: "chatTime",
        language_name: "languageName",
        language_flag: "languageFlag",
        language_names: "languageNames",
        language_flags: "languageFlags",
        place_of: "placeOf",
        places_error: "placesError",
        move_google_map: "moveGoogleMap",
        google_map_controllers: "googleMapControllers",
        ad_mob_supported: "adMobSupported",
        ad_mob_initialize: "adMobInitialize",
        animate_tab: "animateTab",
        tab_key: "tabKey",
        tab_keys: "tabKeys",
        walkthrough_key: "walkthroughKey",
        walkthrough_keys: "walkthroughKeys",
        walkthrough_controllers: "walkthroughControllers",
        periodic_timers: "periodicTimers",
        run_widget_animation: "runWidgetAnimation",
        clear_query_cache: "clearQueryCache",
        clear_query_cache_named: "clearQueryCacheNamed",
        query_request_key: "queryRequestKey",
        query_path: "queryPath",
        query_limit: "queryLimit",
        backend_stream: "backendStream",
        backend_refreshes: "backendRefreshes",
        backend_configurations: "backendConfigurations",
        refresh_backend_request: "refreshBackendRequest",
        firestore_query: "firestoreQuery",
        supabase_query: "supabaseQuery",
        appwrite_query: "appwriteQuery",
        algolia_query: "algoliaQuery",
        algolia_search: "algoliaSearch",
        sqlite_read: "sqliteRead",
        listen_to_loaded_documents: "listenToLoadedDocuments",
        document_references: "documentReferences",
        upload_user_id: "uploadUserId",
        uploaded_file_urls: "uploadedFileUrls",
        audio_recorder: "appAudioRecorder",
        recorded_audio: "lastRecordedAudio",
        radians_per_degree: "radiansPerDegree",

        support_dir: "core",
        util_file: "util.dart",
        theme_file: "app_theme.dart",
        widgets_file: "widgets.dart",
        button_tab_bar_file: "widgets/full_button_tab_bar.dart",
        data_table_file: "widgets/full_data_table.dart",
        styled_border_file: "widgets/full_styled_border.dart",
        focusable_action_detector_file: "widgets/full_focus_indicator.dart",
        expanded_image_view_file: "widgets/full_expanded_image_view.dart",
        chat_manager_file: "chat_manager.dart",
        builtin_enums_file: "list_scroll_direction.dart",

        page_suffix: "",
        page_file_suffix: "",
        component_suffix: "",
        component_file_suffix: "",

        private_prefix: "_",
        persist_prefix: "",
        brightness_define: "APP_BRIGHTNESS",
        product: "FullApp",
    };

    pub fn apply(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('«') {
            out.push_str(&rest[..start]);
            let after = &rest[start + '«'.len_utf8()..];
            match after.find('»').and_then(|end| Some((end, self.get(&after[..end])?))) {
                Some((end, name)) => {
                    out.push_str(name);
                    rest = &after[end + '»'.len_utf8()..];
                }
                None => {
                    out.push('«');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    pub fn support(&self, file: &str) -> String {
        format!("{}/{file}", self.support_dir)
    }

    pub fn is_file_field(field: &str) -> bool {
        field.ends_with("_file")
    }

    pub fn support_import(&self, file: &str) -> String {
        format!("/{}/{file}", self.support_dir)
    }

    pub fn support_imports(&self) -> String {
        [self.theme_file, self.util_file, self.widgets_file].map(|f| format!("import '{}';\n", self.support_import(f))).concat()
    }

    pub fn page_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.suffix(name, self.page_suffix, false))
    }

    pub fn component_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.suffix(name, self.component_suffix, false))
    }

    pub fn page_path(&self, name: &str) -> String {
        let s = snake(name);
        format!("pages/{s}/{s}{}.dart", self.suffix(name, self.page_file_suffix, true))
    }

    pub fn component_path(&self, name: &str) -> String {
        format!("components/{}{}.dart", snake(name), self.suffix(name, self.component_file_suffix, true))
    }

    fn suffix(&self, name: &str, suffix: &'static str, file: bool) -> &'static str {
        if !suffix.is_empty() { return suffix; }
        let class = pascal(name);
        let taken = TAKEN_CLASS_NAMES.contains(&class.as_str()) || flutter_class(&class) || Self::FIELDS.iter().any(|f| self.get(f) == Some(class.as_str()));
        match (taken, file) {
            (false, _) => suffix,
            (true, true) => "_widget",
            (true, false) => "Widget",
        }
    }
}

fn flutter_class(class: &str) -> bool {
    static NAMES: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| include_str!("../../../../../../asset/flutter-class-names.txt").lines().map(str::trim).filter(|l| !l.is_empty()).collect()).contains(class)
}

const TAKEN_CLASS_NAMES: &[&str] = &[
    "Object", "String", "Function", "Type", "Symbol", "List", "Map", "Set", "Iterable", "Future", "Stream", "Timer",
    "Duration", "DateTime", "Uri", "Error", "Exception", "Record", "Enum", "Null", "Never", "Pattern", "Match",
    "RegExp", "Completer", "Random", "Point", "Rectangle", "File", "Directory", "Platform", "Process", "Socket",
    "Align", "AlertDialog", "AnimatedBuilder", "AnimatedContainer", "AnimatedOpacity", "AnimatedSwitcher", "App",
    "AppBar", "AspectRatio", "Autocomplete", "Badge", "Banner", "Baseline", "BottomAppBar", "BottomNavigationBar",
    "BottomSheet", "Builder", "Button", "ButtonBar", "Card", "Carousel", "CarouselView", "Center", "Checkbox", "Chip",
    "CircleAvatar", "ClipOval", "ClipPath", "ClipRRect", "ClipRect", "CloseButton", "Column", "ConstrainedBox",
    "Container", "CustomPaint", "DataTable", "DatePickerDialog", "DecoratedBox", "Dialog", "Directionality",
    "Dismissible", "Divider", "Draggable", "DragTarget", "Drawer", "DrawerHeader", "DropdownButton", "DropdownMenu",
    "ElevatedButton", "ExpansionPanel", "ExpansionTile", "Expanded", "FadeTransition", "FilledButton", "Flexible",
    "Flex", "FloatingActionButton", "Flow", "FittedBox", "Focus", "Form", "FormField", "FractionallySizedBox",
    "GestureDetector", "GridTile", "GridView", "Hero", "Icon", "IconButton", "Image", "Ink", "InkWell",
    "InputChip", "IntrinsicHeight", "IntrinsicWidth", "LayoutBuilder", "LimitedBox", "LinearProgressIndicator",
    "ListBody", "ListTile", "ListView", "Listener", "Material", "MaterialApp", "MaterialBanner", "Menu", "MenuBar",
    "Navigator", "NavigationBar", "NavigationDrawer", "NavigationRail", "Offstage", "Opacity", "OutlinedButton",
    "Overlay", "OverflowBar", "Padding", "Page", "PageView", "Placeholder", "PopScope", "PopupMenuButton",
    "Positioned", "PreferredSize", "ProgressIndicator", "Radio", "RangeSlider", "RefreshIndicator", "RichText",
    "Route", "Row", "SafeArea", "Scaffold", "Scrollbar", "SearchBar", "SearchAnchor", "SegmentedButton", "Semantics",
    "SimpleDialog", "SingleChildScrollView", "SizedBox", "Slider", "SliverAppBar", "SliverList", "SnackBar", "Spacer",
    "Stack", "Stepper", "Step", "Switch", "Tab", "TabBar", "TabBarView", "Table", "TableRow", "Text", "TextButton",
    "TextField", "TextFormField", "Theme", "Title", "ToggleButtons", "Tooltip", "Transform", "View", "Visibility",
    "Widget", "Wrap",
    "Action", "Actions", "Alignment", "Animation", "AnimationController", "Border", "BorderRadius", "BorderSide",
    "BoxDecoration", "BoxShadow", "BuildContext", "Clipboard", "Color", "ColorScheme", "Colors", "Curve", "Curves",
    "Decoration", "EdgeInsets", "Element", "Gradient", "Icons", "IconData", "Intent", "Key", "Locale", "Offset",
    "Radius", "Rect", "Shadow", "Size", "State", "StatefulWidget", "StatelessWidget", "TextStyle", "TextTheme",
    "ThemeData", "ThemeMode", "Velocity", "Provider", "Consumer", "Selector", "Create", "RatingBar", "AudioPlayer",
    "Header", "Footer",
    "Share", "SharePlus", "TextSearch", "TextSearchItem", "GoogleFonts", "Lottie", "Timestamp", "DateFormat", "NumberFormat",
];

pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

pub fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for (i, c) in name.chars().enumerate() {
        if !c.is_alphanumeric() {
            up = true;
            continue;
        }
        if i == 0 {
            out.extend(c.to_lowercase());
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

pub fn pascal(name: &str) -> String {
    let c = camel(name);
    let mut ch = c.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().collect::<String>() + ch.as_str(),
        None => "Page".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    const EXCEPTIONS: &[(&str, &str, &str)] = &[
        ("module/build/src/editor/data/sources.rs", "FFUploadedFile", "FlutterFlow's class, which imported custom code names"),
        ("module/build/src/import/flutterflow/mod.rs", "*", "reads FlutterFlow's project files"),
        ("module/build/src/export/project_yaml.rs", "FFPlace", "a type name of FlutterFlow's YAML format"),
        ("module/build/src/export/project_yaml.rs", "FFUploadedFile", "a type name of FlutterFlow's YAML format"),
        ("module/build/src/ai/builder/project.rs", "flutter_flow", "the old instructions, recognised by their exact text"),
        ("module/build/src/export/codegen/custom_rewrite.rs", "*", "rewrites FlutterFlow's names in the custom code"),
        ("module/build/src/ai/builder/project.rs", "FFAppState", "the agent is told not to write it"),
        ("module/build/src/ai/builder/project.rs", "FlutterFlowTheme", "the agent is told not to write it"),
        ("module/build/src/ai/builder/project.rs", "FFButtonWidget", "the agent is told not to write it"),
    ];

    fn sources() -> Vec<PathBuf> {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() { walk(&path, out) } else if path.extension().is_some_and(|e| e == "rs" || e == "dart") { out.push(path) }
            }
        }
        let mut out = vec![];
        walk(&crate::repo::root().join("module/build/src"), &mut out);
        walk(&crate::repo::root().join("module/build/core/src"), &mut out);
        out.sort();
        out
    }

    fn relative(path: &Path) -> String {
        path.strip_prefix(crate::repo::root()).unwrap().to_string_lossy().replace('\\', "/").replacen("module/build/core/src/", "module/build/src/", 1)
    }

    fn literals(path: &Path, text: &str) -> Vec<(usize, String)> {
        let name = path.file_name().unwrap().to_string_lossy();
        if name.ends_with("tests.rs") || relative(path).contains("/tests/") { return vec![]; }
        let b = text.as_bytes();
        let line = |i: usize| text[..i].matches('\n').count() + 1;
        let mut out = vec![];
        let mut i = 0;
        let item_end = |mut j: usize| -> usize {
            let mut depth = 0;
            while j < b.len() {
                match b[j] {
                    b'{' => depth += 1,
                    b'}' => { depth -= 1; if depth == 0 { return j + 1; } }
                    b';' if depth == 0 => return j + 1,
                    b'"' => { j += 1; while j < b.len() && b[j] != b'"' { if b[j] == b'\\' { j += 1; } j += 1; } }
                    b'/' if b.get(j + 1) == Some(&b'/') => { while j < b.len() && b[j] != b'\n' { j += 1; } }
                    _ => {}
                }
                j += 1;
            }
            j
        };
        while i < b.len() {
            let rest = &text[i..];
            if rest.starts_with("#[cfg(test)]") || rest.starts_with("#[test]") {
                i = item_end(i);
            } else if rest.starts_with("//") {
                i += rest.find('\n').unwrap_or(rest.len());
            } else if rest.starts_with("/*") {
                i += rest.find("*/").map_or(rest.len(), |e| e + 2);
            } else if rest.starts_with("include_str!(") || rest.starts_with("include_bytes!(") {
                i += rest.find(')').unwrap_or(rest.len());
            } else if b[i] == b'r' && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')) && rest[1..].trim_start_matches('#').starts_with('"') {
                let hashes = rest[1..].len() - rest[1..].trim_start_matches('#').len();
                let start = i + 2 + hashes;
                let close = format!("\"{}", "#".repeat(hashes));
                let end = start + text[start..].find(&close).unwrap();
                out.push((line(start), text[start..end].to_string()));
                i = end + close.len();
            } else if b[i] == b'"' {
                let mut j = i + 1;
                while b[j] != b'"' { if b[j] == b'\\' { j += 1; } j += 1; }
                out.push((line(i), text[i + 1..j].to_string()));
                i = j + 1;
            } else if b[i] == b'\'' {
                let close = rest.char_indices().skip(1).take(12).find(|&(k, c)| c == '\'' && !(k == 2 && rest[1..].starts_with('\\'))).map(|(k, _)| k);
                i += match close { Some(k) if !rest[1..k].contains(' ') || k == 2 => k + 1, _ => 1 };
            } else {
                i += text[i..].chars().next().unwrap().len_utf8();
            }
        }
        out
    }

    fn names_in(text: &str) -> Vec<&'static str> {
        let n = Names::FLUTTERFLOW;
        let skip = [n.page_suffix, n.page_file_suffix, n.component_suffix, n.component_file_suffix, n.support_dir, n.private_prefix, n.persist_prefix, n.product];
        let mut found = vec![];
        for field in Names::FIELDS {
            let name = n.get(field).unwrap();
            if skip.contains(&name) { continue; }
            let hit = if name.ends_with(".dart") { text.contains(name) } else {
                text.match_indices(name).any(|(i, _)| {
                    let before = text[..i].chars().next_back();
                    let after = text[i + name.len()..].chars().next();
                    !before.is_some_and(|c| c.is_ascii_alphanumeric()) && !after.is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                })
            };
            if hit { found.push(name); }
        }
        if ["/", "'", "\""].iter().any(|before| text.contains(&format!("{before}{}/", n.support_dir))) { found.push(n.support_dir); }
        found
    }

    #[test]
    fn no_exported_name_is_written_outside_the_table() {
        let mut found = vec![];
        for path in sources() {
            let file = relative(&path);
            if file == "module/build/src/export/codegen/names.rs" { continue; }
            let text = std::fs::read_to_string(&path).unwrap();
            let parts = if file.ends_with(".dart") { vec![(1, text.clone())] } else { literals(&path, &text) };
            for (line, part) in parts {
                for name in names_in(&part) {
                    if EXCEPTIONS.iter().any(|(f, n, _)| *f == file && (*n == "*" || *n == name)) { continue; }
                    found.push(format!("{file}:{line}: {name}"));
                }
            }
        }
        assert!(found.is_empty(), "names of the exported code written outside src/codegen/names.rs (say them through Names, or add a justified exception):\n{}", found.join("\n"));
    }

    #[test]
    fn every_token_names_a_field() {
        let mut unknown = vec![];
        for path in sources() {
            let file = relative(&path);
            if file == "module/build/src/export/codegen/names.rs" { continue; }
            let text = std::fs::read_to_string(&path).unwrap();
            let parts = if file.ends_with(".dart") { vec![(1, text.clone())] } else { literals(&path, &text) };
            for (line, part) in parts {
                for (i, _) in part.match_indices('«') {
                    let token = &part[i + '«'.len_utf8()..];
                    let Some(end) = token.find('»') else { continue };
                    let field = &token[..end];
                    if !field.is_empty() && field.chars().all(|c| c.is_ascii_lowercase() || c == '_') && Names::FLUTTERFLOW.get(field).is_none() {
                        unknown.push(format!("{file}:{line}: «{field}»"));
                    }
                }
            }
        }
        assert!(unknown.is_empty(), "tokens that name no field of Names:\n{}", unknown.join("\n"));
    }

    #[test]
    fn standard_names_are_standard() {
        let n = Names::STANDARD;
        let mut seen = std::collections::HashMap::new();
        for field in Names::FIELDS {
            let name = n.get(field).unwrap();
            assert!(!name.starts_with("FF") && !name.starts_with("ff") && !name.starts_with("_ff") && !name.contains("FlutterFlow") && !name.contains("flutter_flow"), "{field}: {name}");
            if name.is_empty() { continue; }
            if let Some(other) = seen.insert(name, field) { panic!("{field} and {other} are both {name}"); }
        }
    }

    #[test]
    fn standard_pages_and_components_are_named_without_widget() {
        let n = Names::STANDARD;
        assert_eq!(n.page_class("home page"), "HomePage");
        assert_eq!(n.page_path("Home Page"), "pages/home_page/home_page.dart");
        assert_eq!(n.component_class("Price Tag"), "PriceTag");
        assert_eq!(n.component_path("PriceTag"), "components/price_tag.dart");
        for (name, class, path) in [("Card", "CardWidget", "components/card_widget.dart"), ("header", "HeaderWidget", "components/header_widget.dart"), ("Timer", "TimerWidget", "components/timer_widget.dart"), ("App State", "AppStateWidget", "components/app_state_widget.dart")] {
            assert_eq!((n.component_class(name).as_str(), n.component_path(name).as_str()), (class, path));
        }
        assert_eq!(n.page_class("Scaffold"), "ScaffoldWidget");
        assert_eq!(n.page_path("Scaffold"), "pages/scaffold/scaffold_widget.dart");
    }

    #[test]
    fn tokens_are_replaced_and_the_rest_kept() {
        let n = Names::STANDARD;
        assert_eq!(n.apply("class «app_state» {} «nothing» « text » «"), "class AppState {} «nothing» « text » «");
        assert_eq!(n.apply("import '/«support_dir»/«util_file»';"), "import '/core/util.dart';");
        let n = Names::FLUTTERFLOW;
        assert_eq!(n.page_class("home page"), "HomePageWidget");
        assert_eq!(n.page_path("Home Page"), "pages/home_page/home_page_widget.dart");
        assert_eq!(n.component_path("Card"), "components/card_widget.dart");
    }
}
