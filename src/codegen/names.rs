//! The names of the exported code: one table per code style (`Names`), and the Dart names made from the project's
//! names (snake_case files, camelCase fields, PascalCase classes).
//!
//! Every name the exported code gives its own classes, helpers, files and folders is written here and only here: the
//! generator reads it from the table of the project's style (`Names::of`, carried by `Gen::names`). The Dart the
//! generator holds as text (src/*.dart, the helpers written as raw strings) says those names as tokens, `«field»`,
//! replaced by `Names::apply` when the file is written. Today there is one style, FlutterFlow's (`Names::FLUTTERFLOW`);
//! PLAN_CODE_PROPRE.md phase 4 adds the standard one.

use crate::model::Project;

/// Declares the table: its fields (each one a name of the exported code), `Names::get` and `Names::FIELDS`.
macro_rules! names {
    ($( $(#[$doc:meta])* $field:ident ),* $(,)?) => {
        /// The names of the exported code in one code style.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Names {
            $( $(#[$doc])* pub $field: &'static str, )*
        }

        impl Names {
            /// Every field's name, as tokens say them (`«field»`).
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
    /// Pick Color's dialog.
    show_color_picker,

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
}

impl Names {
    /// FlutterFlow's names: the code exported today.
    pub const FLUTTERFLOW: Names = Names {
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
        show_color_picker: "showFFColorPicker",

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
    };

    /// The names of the project's code style. There is one style today; the export setting that chooses it comes
    /// with the standard style (PLAN_CODE_PROPRE.md phase 4).
    pub fn of(_project: &Project) -> &'static Names {
        &Self::FLUTTERFLOW
    }

    /// `text` with its tokens (`«field»`) replaced by this table's names. A token that names no field stays as it is
    /// (the test `codegen::names::tests::every_token_names_a_field` keeps there being none).
    pub fn apply(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('«') {
            out.push_str(&rest[..start]);
            let after = &rest[start + '«'.len_utf8()..];
            match after.find('»').map(|end| (end, self.get(&after[..end]))) {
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

    /// The class of the page or component named `name` (`HomePageWidget`).
    pub fn page_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.page_suffix)
    }

    pub fn component_class(&self, name: &str) -> String {
        format!("{}{}", pascal(name), self.component_suffix)
    }

    /// A page's file from lib/ (`pages/home_page/home_page_widget.dart`).
    pub fn page_path(&self, name: &str) -> String {
        let s = snake(name);
        format!("pages/{s}/{s}{}.dart", self.page_file_suffix)
    }

    /// A component's file from lib/ (`components/card_widget.dart`).
    pub fn component_path(&self, name: &str) -> String {
        format!("components/{}{}.dart", snake(name), self.component_file_suffix)
    }
}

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
