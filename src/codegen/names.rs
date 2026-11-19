//! The names of the exported code: one table per code style (`Names`), and the Dart names made from the project's
//! names (snake_case files, camelCase fields, PascalCase classes).
//!
//! Every name the exported code gives its own classes, helpers, files and folders is written here and only here: the
//! generator reads it from the table of the project's style (`Names::of`, carried by `Gen::names`). The Dart the
//! generator holds as text (src/*.dart, the helpers written as raw strings) says those names as tokens, `«field»`,
//! replaced by `Names::apply` when the file is written.
//!
//! # Two code styles (PLAN_CODE_PROPRE.md phase 4)
//!
//! The project's setting « Style du code » (`CodeStyle::SETTING`, Settings › Environment and the code viewer) picks
//! the table: `Names::FLUTTERFLOW` (the default: every project made before, the T5 reference `golden/code/`) or
//! `Names::STANDARD` (`golden/code_standard/`). Phase 6 keeps only the standard one. Where the generator has to choose
//! between the styles there is one way to do it, in this order:
//!
//! 1. **A name** (class, helper, file, folder, key, define): a field of the table, read as `n.field` / `«field»`. Both
//!    styles write the same code; nothing to test.
//! 2. **A different code shape** (lots 4b to 4i: `context.select`, `Theme.of`, `FilledButton`, `const`…): test
//!    `names.is_standard()` where the code is written. In a widget or an action, `g.standard()` (`Gen`); elsewhere,
//!    `Names::of(project).is_standard()`. The FlutterFlow branch stays exactly as it is (T5 identical to the byte).
//! 3. **A change over whole files** that is the same everywhere (imports, private fields, the custom code's old
//!    names): a step of `codegen::standard::finish`, which runs over every file in the standard style only. The
//!    app state, the theme and the translations (lots 4b-4d) are such steps (`standard_state`, `standard_theme`,
//!    `standard_l10n`): the generator keeps writing `AppState().x`, `AppTheme.of(context).x` and
//!    `AppLocalizations.of(context).getText(…)`, the shapes the canvas reads in the widgets' code
//!    (crate::layout::style, crate::layout::forms), and the step says them as Flutter does.
//!
//! A comment of the exported code that cites the original says it as `«flutterflow:…»` (kept in FlutterFlow's style
//! only, `«standard:…»` the other way round) or names the product `«product»`: the standard style has no
//! « FlutterFlow » in its comments.

use crate::model::Project;

/// The code style of the export (« Style du code », PLAN_CODE_PROPRE.md phase 4): FlutterFlow's (the code exported
/// until now, the T5 reference `golden/code/`) or the standard one (`golden/code_standard/`). Phase 6 keeps only the
/// standard one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeStyle {
    #[default]
    FlutterFlow,
    Standard,
}

impl CodeStyle {
    /// The project setting that holds the style; a project without it (every project made before) is FlutterFlow's.
    pub const SETTING: &'static str = "export.code_style";
    /// The setting's values, as the editor shows them.
    pub const LABELS: [&'static str; 2] = ["FlutterFlow", "Standard"];

    pub fn of(project: &Project) -> CodeStyle {
        match project.settings.get(Self::SETTING).map(String::as_str) {
            Some("Standard") => CodeStyle::Standard,
            _ => CodeStyle::FlutterFlow,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CodeStyle::FlutterFlow => "FlutterFlow",
            CodeStyle::Standard => "Standard",
        }
    }

    /// Sets the project's style (FlutterFlow, the default, leaves no setting).
    pub fn set(self, project: &mut Project) {
        match self {
            CodeStyle::FlutterFlow => { project.settings.remove(Self::SETTING); }
            CodeStyle::Standard => { project.settings.insert(Self::SETTING.into(), "Standard".into()); }
        }
    }
}

/// Declares the table: its fields (each one a name of the exported code), `Names::get` and `Names::FIELDS`.
macro_rules! names {
    ($( $(#[$doc:meta])* $field:ident ),* $(,)?) => {
        /// The names of the exported code in one code style.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Names {
            /// The style these names are of: the one way to choose between the styles (see the top of this file).
            pub style: CodeStyle,
            $( $(#[$doc])* pub $field: &'static str, )*
        }

        impl Names {
            /// Every field's name, as tokens say them (`«field»`): the tests check the sources against it.
            #[cfg_attr(not(test), allow(dead_code))]
            pub const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];

            /// The name a token says (`field`, without its guillemets).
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
    // ---------------------------------------------------------------- the app's classes

    /// The app state (lib/app_state.dart): `FFAppState()`, `context.watch<FFAppState>()`.
    app_state,
    /// The theme: `FlutterFlowTheme.of(context).primary`.
    theme,
    /// The translations (lib/flutter_flow/internationalization.dart) and their delegates.
    localizations,
    localizations_delegate,
    material_delegate,
    cupertino_delegate,
    widgets_delegate,
    /// The app's constants (lib/app_constants.dart).
    app_constants,
    /// The environment values (lib/environment_values.dart).
    dev_environment,
    /// The app events (lib/app_events/app_events.dart).
    app_event,
    app_event_scope,
    app_event_service,
    /// The variable sources' services (lib/flutter_flow/variable_sources.dart): the class, its instance, the route
    /// observer class and its instance.
    variable_services_class,
    variable_services,
    variable_route_observer,
    route_observer,
    /// The API call helper and its response.
    api,
    api_response,
    /// A picked or recorded file, a picked place, an AI agent's configuration and the agents.
    uploaded_file,
    place,
    ai_agent,
    ai_agents,
    /// The group chats' manager.
    chat_manager,
    /// The enums' and maps' extensions.
    enum_extensions,
    enum_list_extensions,
    map_without_nulls,
    /// A list's scroll direction (the enum, the extension getter on ScrollDirection, the extension).
    scroll_direction,
    scroll_direction_getter,
    scroll_direction_from_flutter,
    /// A backend query's widget, a paginated table's source, a Flippable Card's effect.
    backend_query,
    table_source,
    flip_effect,

    // ---------------------------------------------------------------- the widgets of lib/flutter_flow/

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
    embed,
    lottie_animation,
    lottie_controller,
    tooltip_on_focus,
    focus_indicator,
    animated_widget,
    credit_card_form,
    checkbox_group,
    /// A Choice Chips' option and the look of its chips.
    chip_data,
    chip_style,

    // ---------------------------------------------------------------- helper functions and globals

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

    // ---------------------------------------------------------------- files and folders

    /// The folder of the support files under lib/ (`lib/flutter_flow/`, imported as `/flutter_flow/…`).
    support_dir,
    /// The support files of that folder.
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

    // ---------------------------------------------------------------- pages and components

    /// The end of a page's class (`HomePageWidget`) and of its file (`home_page_widget.dart`).
    page_suffix,
    page_file_suffix,
    /// The same for a component.
    component_suffix,
    component_file_suffix,

    // ---------------------------------------------------------------- contracts and words

    /// The start of a State class's private fields (`_ffValues`, `_ffFocus`…): the generator writes `_ff`, and
    /// `standard::finish` turns `_ffValues` into this prefix + `values` (`_values`) in the standard style.
    private_prefix,
    /// The start of the keys under which the app state's persisted values are stored (`ff_<name>`).
    persist_prefix,
    /// The `--dart-define` Local Run passes for the light or dark mode (crate::localrun, util file).
    brightness_define,
    /// The product's name, in the comments of the exported code.
    product,
}

impl Names {
    /// FlutterFlow's names: the code exported today.
    pub const FLUTTERFLOW: Names = Names {
        style: CodeStyle::FlutterFlow,
        app_state: "FFAppState",
        theme: "FlutterFlowTheme",
        localizations: "FFLocalizations",
        localizations_delegate: "FFLocalizationsDelegate",
        material_delegate: "FFMaterialDelegate",
        cupertino_delegate: "FFCupertinoDelegate",
        widgets_delegate: "FFWidgetsDelegate",
        app_constants: "FFAppConstants",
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

    /// The standard names (PLAN_CODE_PROPRE.md phase 4): Flutter's name when there is one, `Full…` for what is
    /// FullApp's own, no `FF` / `ff` / `FlutterFlow` / `flutter_flow`. The lots after 4a and 4h replace some of these
    /// classes by Flutter's own (4b state, 4c theme, 4d translations, 4e widgets): their names here are the ones the
    /// code has until then.
    pub const STANDARD: Names = Names {
        style: CodeStyle::Standard,
        app_state: "AppState",
        theme: "AppTheme",
        localizations: "AppLocalizations",
        localizations_delegate: "AppLocalizationsDelegate",
        material_delegate: "FallbackMaterialLocalizationsDelegate",
        cupertino_delegate: "FallbackCupertinoLocalizationsDelegate",
        widgets_delegate: "FallbackWidgetsLocalizationsDelegate",
        app_constants: "AppConstants",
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

    /// The names of the project's code style: its setting « Style du code » (`CodeStyle::of`).
    pub fn of(project: &Project) -> &'static Names {
        match CodeStyle::of(project) {
            CodeStyle::FlutterFlow => &Self::FLUTTERFLOW,
            CodeStyle::Standard => &Self::STANDARD,
        }
    }

    /// Whether these are the standard style's names: the test the generator makes where the two styles write
    /// different code (not only different names).
    pub fn is_standard(&self) -> bool {
        self.style == CodeStyle::Standard
    }

    /// `text` with its tokens (`«field»`) replaced by this table's names. A token that names no field stays as it is
    /// (the test `codegen::names::tests::every_token_names_a_field` keeps there being none). `«flutterflow:text»` is
    /// `text` in FlutterFlow's style and nothing in the standard one, `«standard:text»` the other way round (a comment
    /// that cites the original; `text` holds no `»`).
    pub fn apply(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('«') {
            out.push_str(&rest[..start]);
            let after = &rest[start + '«'.len_utf8()..];
            let style_only = [(FLUTTERFLOW_ONLY, CodeStyle::FlutterFlow), (STANDARD_ONLY, CodeStyle::Standard)].into_iter().find(|(start, _)| after.starts_with(start));
            match after.find('»').map(|end| (end, style_only.map(|(start, _)| &after[start.len()..end]).or(self.get(&after[..end])))) {
                // «flutterflow:text», «standard:text»: text only in that style (a comment that cites the original).
                Some((end, Some(text))) if style_only.is_some() => {
                    if style_only.is_some_and(|(_, style)| style == self.style) { out.push_str(text); }
                    rest = &after[end + '»'.len_utf8()..];
                }
                Some((end, Some(name))) => {
                    out.push_str(name);
                    rest = &after[end + '»'.len_utf8()..];
                }
                _ => {
                    out.push('«');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// A support file's path from lib/ (`flutter_flow/flutter_flow_util.dart`), as main.dart imports it.
    pub fn support(&self, file: &str) -> String {
        format!("{}/{file}", self.support_dir)
    }

    /// A support file's package path (`/flutter_flow/flutter_flow_util.dart`), as the other files import it.
    pub fn support_import(&self, file: &str) -> String {
        format!("/{}/{file}", self.support_dir)
    }

    /// The support files every page, component and action block imports: theme, util, widgets.
    pub fn support_imports(&self) -> String {
        [self.theme_file, self.util_file, self.widgets_file].map(|f| format!("import '{}';\n", self.support_import(f))).concat()
    }

    /// The class of the page or component named `name` (`HomePageWidget`; `HomePage` in the standard style).
    pub fn page_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.suffix(name, self.page_suffix, false))
    }

    pub fn component_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.suffix(name, self.component_suffix, false))
    }

    /// A page's file from lib/ (`pages/home_page/home_page_widget.dart`; `pages/home_page/home_page.dart`).
    pub fn page_path(&self, name: &str) -> String {
        let s = snake(name);
        format!("pages/{s}/{s}{}.dart", self.suffix(name, self.page_file_suffix, true))
    }

    /// A component's file from lib/ (`components/card_widget.dart`; `components/price_tag.dart`).
    pub fn component_path(&self, name: &str) -> String {
        format!("components/{}{}.dart", snake(name), self.suffix(name, self.component_file_suffix, true))
    }

    /// The end of a page's or component's class or file name. Without one (the standard style), a page or component
    /// named like a class of Flutter, Dart or the exported code (`Card`, `Header`, `Timer`, `AppState`) keeps the
    /// FlutterFlow suffix (`CardWidget`, `card_widget.dart`): its class would hide the other one, or clash with it.
    fn suffix(&self, name: &str, suffix: &'static str, file: bool) -> &'static str {
        if !suffix.is_empty() || !self.is_standard() { return suffix; }
        let class = pascal(name);
        let taken = TAKEN_CLASS_NAMES.contains(&class.as_str()) || Self::FIELDS.iter().any(|f| self.get(f) == Some(class.as_str()));
        match (taken, file) {
            (false, _) => suffix,
            (true, true) => Self::FLUTTERFLOW.page_file_suffix,
            (true, false) => Self::FLUTTERFLOW.page_suffix,
        }
    }
}

/// The start of a token whose text is only in FlutterFlow's style, or only in the standard one (`Names::apply`).
const FLUTTERFLOW_ONLY: &str = "flutterflow:";
const STANDARD_ONLY: &str = "standard:";

/// Classes a page or component of the standard style can't be named after (`Names::suffix`): Flutter's widgets and
/// classes the exported code uses or a person would name a page or component after, and Dart's.
const TAKEN_CLASS_NAMES: &[&str] = &[
    // Dart
    "Object", "String", "Function", "Type", "Symbol", "List", "Map", "Set", "Iterable", "Future", "Stream", "Timer",
    "Duration", "DateTime", "Uri", "Error", "Exception", "Record", "Enum", "Null", "Never", "Pattern", "Match",
    "RegExp", "Completer", "Random", "Point", "Rectangle", "File", "Directory", "Platform", "Process", "Socket",
    // Flutter's widgets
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
    // Flutter's classes
    "Action", "Actions", "Alignment", "Animation", "AnimationController", "Border", "BorderRadius", "BorderSide",
    "BoxDecoration", "BoxShadow", "BuildContext", "Clipboard", "Color", "ColorScheme", "Colors", "Curve", "Curves",
    "Decoration", "EdgeInsets", "Element", "Gradient", "Icons", "IconData", "Intent", "Key", "Locale", "Offset",
    "Radius", "Rect", "Shadow", "Size", "State", "StatefulWidget", "StatelessWidget", "TextStyle", "TextTheme",
    "ThemeData", "ThemeMode", "Velocity", "Provider", "Consumer", "Selector",
    // Named in PLAN_CODE_PROPRE.md's decision: too close to Flutter's own (DrawerHeader…) to be a clear class name.
    "Header", "Footer",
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

    /// Names of the table written elsewhere on purpose: (file, name, why).
    const EXCEPTIONS: &[(&str, &str, &str)] = &[
        // The import of FlutterFlow projects reads their format, in their names (PLAN_CODE_PROPRE.md).
        ("src/ff_import.rs", "*", "reads FlutterFlow's project files"),
        // "Download Project YAMLs" writes FlutterFlow's YAML format: its type names are the format's.
        ("src/project_yaml.rs", "FFPlace", "a type name of FlutterFlow's YAML format"),
        ("src/project_yaml.rs", "FFUploadedFile", "a type name of FlutterFlow's YAML format"),
        // The agents' instructions as they were written before: an old AGENTS.md is recognised by its exact text.
        ("src/ai_builder.rs", "flutter_flow", "the old instructions, recognised by their exact text"),
        // The custom code written with FlutterFlow's names is rewritten with the standard ones, and the names left
        // over are said (PLAN_CODE_PROPRE.md phase 5): it reads and names them.
        ("src/codegen/custom_rewrite.rs", "*", "rewrites FlutterFlow's names in the custom code"),
        // flowcraft/README.md tells the agent which names never to write in the custom code.
        ("src/ai_builder.rs", "FFAppState", "the agent is told not to write it"),
        ("src/ai_builder.rs", "FlutterFlowTheme", "the agent is told not to write it"),
        ("src/ai_builder.rs", "FFButtonWidget", "the agent is told not to write it"),
    ];

    fn sources() -> Vec<PathBuf> {
        fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() { walk(&path, out) } else if path.extension().is_some_and(|e| e == "rs" || e == "dart") { out.push(path) }
            }
        }
        let mut out = vec![];
        walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
        out.sort();
        out
    }

    fn relative(path: &Path) -> String {
        path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap().to_string_lossy().replace('\\', "/")
    }

    /// The text of a Rust file's string literals outside comments, tests and `include_str!`/`include_bytes!`, each
    /// with its line; a test file has none.
    fn literals(path: &Path, text: &str) -> Vec<(usize, String)> {
        let name = path.file_name().unwrap().to_string_lossy();
        if name.ends_with("tests.rs") || relative(path).contains("/tests/") { return vec![]; }
        let b = text.as_bytes();
        let line = |i: usize| text[..i].matches('\n').count() + 1;
        let mut out = vec![];
        let mut i = 0;
        // The end of the item after a #[cfg(test)] / #[test]: its braces' end, or its `;`.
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
                // A char literal ('"', '\''), or a lifetime.
                let close = rest.char_indices().skip(1).take(12).find(|&(k, c)| c == '\'' && !(k == 2 && rest[1..].starts_with('\\'))).map(|(k, _)| k);
                i += match close { Some(k) if !rest[1..k].contains(' ') || k == 2 => k + 1, _ => 1 };
            } else {
                i += text[i..].chars().next().unwrap().len_utf8();
            }
        }
        out
    }

    /// Where `text` says a name of the table: an identifier that is one (or starts one: `_FFChatState`), a file of the
    /// table, its support folder in a path.
    fn names_in(text: &str) -> Vec<&'static str> {
        let n = Names::FLUTTERFLOW;
        // Suffixes and words the code says in many places (the generator writes `_ff`, `standard::finish` changes it).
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

    /// Every name of the exported code is written in the table only: the generator, its Dart (src/*.dart, the
    /// helpers held as text) and what describes the exported code say it through `Names`.
    #[test]
    fn no_exported_name_is_written_outside_the_table() {
        let mut found = vec![];
        for path in sources() {
            let file = relative(&path);
            if file == "src/codegen/names.rs" { continue; }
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

    /// Every token («field») of the sources names a field of the table.
    #[test]
    fn every_token_names_a_field() {
        let mut unknown = vec![];
        for path in sources() {
            let file = relative(&path);
            if file == "src/codegen/names.rs" { continue; }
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

    /// A project made before the setting (no `export.code_style`) is exported in FlutterFlow's style.
    #[test]
    fn a_project_without_the_setting_is_flutterflow_style() {
        let mut project = Project::blank("Old");
        project.settings.remove(CodeStyle::SETTING);
        let json = serde_json::to_string(&project).unwrap();
        assert!(!json.contains(CodeStyle::SETTING));
        let opened = crate::model::project_from_json(&json).unwrap();
        assert_eq!(CodeStyle::of(&opened), CodeStyle::FlutterFlow);
        assert_eq!(Names::of(&opened), &Names::FLUTTERFLOW);
        let mut standard = opened.clone();
        CodeStyle::Standard.set(&mut standard);
        let reopened = crate::model::project_from_json(&serde_json::to_string(&standard).unwrap()).unwrap();
        assert_eq!(Names::of(&reopened), &Names::STANDARD);
        // The editor's combo box writes the label; FlutterFlow's leaves no setting.
        CodeStyle::FlutterFlow.set(&mut standard);
        assert!(!standard.settings.contains_key(CodeStyle::SETTING));
    }

    /// The standard names say no FlutterFlow name and are all different.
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
        assert!(n.is_standard() && !Names::FLUTTERFLOW.is_standard());
    }

    /// Without a suffix, a page or component named like a Flutter class keeps FlutterFlow's.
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
    fn style_tokens_keep_their_style_only() {
        let text = "// «flutterflow:FlutterFlow's»«standard:The» «product» proxy «flutterflow:(flutterflow_ui)»« français »";
        assert_eq!(Names::FLUTTERFLOW.apply(text), "// FlutterFlow's FlutterFlow proxy (flutterflow_ui)« français »");
        assert_eq!(Names::STANDARD.apply(text), "// The FullApp proxy « français »");
    }

    #[test]
    fn tokens_are_replaced_and_the_rest_kept() {
        let n = Names::FLUTTERFLOW;
        assert_eq!(n.apply("class «app_state» {} «nothing» « text » «"), "class FFAppState {} «nothing» « text » «");
        assert_eq!(n.apply("import '/«support_dir»/«util_file»';"), "import '/flutter_flow/flutter_flow_util.dart';");
        assert_eq!(n.page_class("home page"), "HomePageWidget");
        assert_eq!(n.page_path("Home Page"), "pages/home_page/home_page_widget.dart");
        assert_eq!(n.component_path("Card"), "components/card_widget.dart");
    }
}
