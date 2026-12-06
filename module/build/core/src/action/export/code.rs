use super::*;

pub const APPWRITE_UNSUPPORTED: &str = "Appwrite Auth signs in with email and password, Google, Apple or anonymously: GitHub, JWT and phone sign in are not supported.";

pub fn problems(c: &ActionCall, p: &Project) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let label = crate::action::def(&c.kind).map(|d| d.label).unwrap_or("Action");
    let empty = |k: &str| c.get(k).trim().is_empty();
    let needs_firebase = |v: &mut Vec<String>| if !firebase(p) { v.push(FIREBASE_SETUP.into()) };
    let needs_supabase = |v: &mut Vec<String>| if !supabase(p) { v.push(crate::action::online::supabase_missing(label, p)) };
    let needs_appwrite = |v: &mut Vec<String>| if !appwrite(p) { v.push(format!("{label} needs Appwrite: enable it and set the API endpoint and project ID in Settings -> Appwrite.")) };
    match c.kind.as_str() {
        "create_document" | "update_document" => {
            needs_firebase(&mut v);
            let name = c.get("collection");
            if c.kind == "update_document" && empty("document") {
                v.push("Document reference in Update Document action is not properly set.".into());
            }
            if c.kind == "create_document" || !name.trim().is_empty() {
                match collection(p, name) {
                    None => v.push(format!("Non-existent Collection specified in {label} action for {{owner}}.")),
                    Some(col) => {
                        if field_lines(c.get("fields")).iter().any(|(f, _)| !col.fields.iter().any(|x| x.name == *f)) {
                            v.push(format!("{label} action data for {} contains a non-existent field.", col.name));
                        }
                    }
                }
            }
            if c.kind == "update_document" && field_lines(c.get("fields")).is_empty() {
                v.push(format!("{label} action data must contain at least one field."));
            }
        }
        "read_document" => {
            needs_firebase(&mut v);
            if empty("document") {
                v.push("Document reference in Read Document action is not properly set.".into());
            }
        }
        "query_collection" => {
            needs_firebase(&mut v);
            match collection(p, c.get("collection")) {
                None => v.push(format!("Non-existent Collection specified in {label} action for {{owner}}.")),
                Some(col) => if query_filters(c.get("filter")).iter().any(|(f, _, _)| !col.fields.iter().any(|x| x.name == *f)) {
                    v.push(format!("{label} for {} filters on a non-existent field.", col.name));
                },
            }
        }
        "delete_document" => {
            needs_firebase(&mut v);
            if empty("document") {
                v.push("Document reference in Delete Document action is not properly set.".into());
            }
        }
        "firebase_remote_config_fetch" => {
            needs_firebase(&mut v);
        }
        "supabase_signed_url" => {
            needs_supabase(&mut v);
            if empty("path") {
                v.push(format!("{label} needs the file path."));
            }
            if empty("bucket") && setting::supabase::BUCKET.is_blank(p) {
                v.push(format!("{label} needs a bucket (set it here or in Project Settings › Backend › Supabase)."));
            }
        }
        "insert_row" | "update_row" | "delete_row" | "query_rows" => {
            needs_supabase(&mut v);
            match table(p, c.get("table")) {
                None => v.push(format!("{label}: the table \"{}\" isn't in the Supabase schema. Reimport the schema in Project Settings › Backend › Supabase.", c.get("table"))),
                Some(t) => {
                    if c.kind != "delete_row" && c.kind != "query_rows" {
                        if field_lines(c.get("fields")).is_empty() {
                            v.push(format!("{label} action data for {} must contain at least one field.", t.name));
                        } else if field_lines(c.get("fields")).iter().any(|(f, _)| !t.fields.iter().any(|x| x.name == *f)) {
                            v.push(format!("{label} action data for {} contains a non-existent field.", t.name));
                        }
                    }
                    if matches!(c.kind.as_str(), "update_row" | "delete_row") && filter_dart(c.get("filter"), t, p).is_none() {
                        v.push(format!("{label} for {} needs its matching rows: a filter \"column = value\" on one of its columns.", t.name));
                    }
                    if c.kind == "query_rows" && !empty("filter") && filter_dart(c.get("filter"), t, p).is_none() {
                        v.push(format!("The filter of {label} for {} isn't \"column = value\" on one of its columns.", t.name));
                    }
                }
            }
        }
        "appwrite_create_document" | "appwrite_read_document" | "appwrite_update_document" | "appwrite_delete_document" | "appwrite_query_collection" => {
            needs_appwrite(&mut v);
            if empty("collection") {
                v.push(format!("{label} needs its Appwrite collection."));
            } else if let Some(table) = appwrite_collection(p, c.get("collection")) {
                if matches!(c.kind.as_str(), "appwrite_create_document" | "appwrite_update_document")
                    && field_lines(c.get("fields")).iter().any(|(f, _)| !table.fields.iter().any(|x| x.name == *f)) {
                    v.push(format!("{label} action data for {} contains a non-existent field.", table.name));
                }
                if c.kind == "appwrite_query_collection" {
                    for f in c.get("filter").lines().filter_map(parse_appwrite_filter) {
                        if !table.fields.iter().any(|x| x.name == f.field) && !f.field.starts_with('$') {
                            v.push(format!("The filter of {label} uses \"{}\", which isn't a field of {}.", f.field, table.name));
                        }
                    }
                }
            } else if appwrite(p) {
                v.push(format!("{label}: the collection \"{}\" isn't in the imported Appwrite schema. Reimport it in Settings › Backend › Appwrite.", c.get("collection").trim()));
            }
            if matches!(c.kind.as_str(), "appwrite_read_document" | "appwrite_update_document" | "appwrite_delete_document") && empty("document") {
                v.push(format!("{label} needs the document ID."));
            }
            if c.kind == "appwrite_update_document" && field_lines(c.get("fields")).is_empty() {
                v.push(format!("{label} action data must contain at least one field."));
            }
            if c.kind == "appwrite_query_collection" {
                for line in appwrite_unreadable_filters(c) {
                    v.push(format!("Line {line} of the filter of {label} can't be read: write \"field operator value\" with =, !=, >, >=, <, <=, contains, not contains, starts with, ends with, search, is null or is not null."));
                }
            }
        }
        "appwrite_upload_file" => {
            needs_appwrite(&mut v);
            if empty("path") {
                v.push(format!("{label} needs the file path."));
            }
        }
        "appwrite_delete_file" => {
            needs_appwrite(&mut v);
            if empty("file_id") {
                v.push(format!("{label} needs the file ID or URL."));
            }
        }
        "appwrite_function_call" => {
            needs_appwrite(&mut v);
            if empty("function_id") {
                v.push(format!("{label} needs the function ID."));
            }
        }
        "sqlite_query" => {
            if !crate::setting::integration::sqlite::exported(p) {
                v.push(crate::setting::integration::sqlite::ERROR_OFF.into());
            }
            if empty("query") {
                v.push("SQLite Query has no query.".into());
            }
        }
        "sqlite_run_query" => {
            if !crate::setting::integration::sqlite::exported(p) {
                v.push(crate::setting::integration::sqlite::ERROR_OFF.into());
            }
            match crate::setting::integration::sqlite::named_query(p, c.get("query")) {
                None if empty("query") => v.push(format!("{label} needs one of the SQLite queries of Settings › Backend › SQLite.")),
                None => v.push(format!("{label}: there is no SQLite query named \"{}\".", c.get("query").trim())),
                Some((q, _)) => {
                    for r in &q.variables {
                        let (name, _, list, nullable) = crate::setting::integration::sqlite::row_of(r);
                        if !name.trim().is_empty() && !(nullable && !list) && c.get(&format!("arg:{name}")).trim().is_empty() {
                            v.push(format!("{label}: give a value to the variable \"{name}\" of {}.", q.name));
                        }
                    }
                }
            }
        }
        "refresh_database_request" => {
            if node(p, c.get("widget")).is_none_or(|n| n.inspector.backend.is_none()) {
                v.push("Refresh Database Request action for {owner} refers to a widget without a backend query.".into());
            }
        }
        "algolia_search" => {
            if !setting::algolia::ENABLED.on(p) {
                v.push("Algolia search for {owner} cannot be used if Algolia integration is not enabled.".into());
            }
            if empty("index") {
                v.push("Collection not set in Algolia search for {owner}".into());
            }
            if empty("term") {
                v.push("Algolia search {owner} must specify either a search term or location".into());
            }
        }
        "simple_search" if crate::core::bindings::bound(c.get("list")).is_some() => {}
        "simple_search" if !c.get("collection").trim().is_empty() => {
            if !p.collections.iter().any(|x| x.name == c.get("collection").trim()) {
                v.push(format!("The collection \"{}\" searched by the Simple search action for {{owner}} isn't in the project's Firestore schema.", c.get("collection").trim()));
            }
        }
        "simple_search" => {
            if !p.app_state.iter().any(|x| x.name == c.get("list") && x.is_list) {
                v.push("The list to search in the Simple search action for {owner} is not properly set (an app state list).".into());
            }
        }
        kind if AUTH.contains(&kind) => {
            if !setting::auth::ENABLED.on(p) {
                v.push(format!("{label} cannot be used because authentication is not enabled."));
            } else if auth_type(p).is_none() {
            } else {
                let supa = auth_type(p) == Some("Supabase");
                let appwrite = auth_type(p) == Some("Appwrite");
                match kind {
                    _ if appwrite && !crate::setting::integration::appwrite::supports(kind, c.get("provider")) => v.push(APPWRITE_UNSUPPORTED.into()),
                    "login" if c.get("provider") == "JWT Token" && supa => v.push("Login with a JWT Token needs Firebase Auth (Supabase signs in with its own providers).".into()),
                    "login" if matches!(c.get("provider"), "" | "Email") && (empty("email") || empty("password")) => v.push("'Email required!'".trim_matches('\'').into()),
                    "create_account" if empty("email") => v.push("'Email required!'".trim_matches('\'').into()),
                    "phone_sign_in" if empty("phone") => v.push("Phone Number is required and has to start with +.".into()),
                    "verify_sms_code" if empty("code") => v.push("Enter SMS verification code.".into()),
                    "delete_user" if supa => v.push("Delete User needs Firebase Auth: Supabase deletes a user from a server with its service key, which the app doesn't hold.".into()),
                    _ => {}
                }
            }
            for k in ["then", "verify_page"] {
                if !empty(k) && p.page(c.get(k).parse().unwrap_or(0)).is_none() {
                    v.push(format!("{label} navigates to a page that doesn't exist."));
                }
            }
        }
        "expand_image" if empty("image") => v.push("Expand Image needs the image's URL.".into()),
        "tab_bar" if node(p, c.get("widget")).is_none_or(|n| n.kind != Kind::TabBar) => v.push("No TabBar present to control.".into()),
        "google_map" if node(p, c.get("widget")).is_none_or(|n| n.kind != Kind::GoogleMap) => v.push("No GoogleMap present to control.".into()),
        "set_form_field" if node(p, c.get("widget")).is_none_or(|n| !crate::action::form_field_kind(n.kind)) => v.push("Unsupported Set Form Field Widget Type".into()),
        "clear_text_fields" if !empty("widget") && node(p, c.get("widget")).is_none_or(|n| !TEXT_FIELDS.contains(&n.kind)) => v.push("Clear Text Fields/Pin Codes action for {owner} refers to a field that doesn't exist.".into()),
        "multiselect" if node(p, c.get("widget")).is_none_or(|n| !matches!(n.kind, Kind::CheckboxGroup | Kind::ChoiceChips)) => v.push("Clear All/Select All action for {owner} refers to a widget that isn't a Checkbox Group or Choice Chips.".into()),
        "walkthrough" => {
            let tours = crate::setting::visual::tours(p);
            if tours.is_empty() || (!empty("tour") && !tours.iter().any(|t| t.name == c.get("tour"))) {
                v.push("Start Walkthrough action for {owner} refers to a walkthrough that doesn't exist (App Settings › Walkthroughs).".into());
            }
        }
        "download_file" if empty("url") => v.push("File URL must be set.".into()),
        "download_file" if empty("filename") => v.push("Filename must be set.".into()),
        "firebase_analytics" => {
            needs_firebase(&mut v);
            if empty("event") || c.get("event").len() > 40 {
                v.push("Event name in Google Analytics action is not properly set.".into());
            }
        }
        "upload_save_media" if !media_to_firebase(p) && !supabase(p) && !appwrite(p) => v.push("Firebase Auth, Supabase or Appwrite must be properly configured in order to upload data.".into()),
        "upload_save_media" if supabase_uploads(p) && setting::supabase::BUCKET.is_blank(p) => v.push("Upload/Save Media sends the files to Supabase Storage: choose its bucket in Project Settings › Backend › Supabase.".into()),
        "trigger_push_notification" => {
            use crate::setting::app_setting::push;
            let b = push::backend(p);
            if b == "Supabase" || (!push::enabled(p) && push::supabase_push_active(p)) {
                needs_supabase(&mut v);
            } else if b == "Appwrite" || (!push::enabled(p) && push::appwrite_push_active(p)) {
                needs_appwrite(&mut v);
            } else if b == "Firebase FCM Only" {
                needs_firebase(&mut v);
                if !setting::push::ENABLED.on(p) {
                    v.push("Trigger Push Notification needs Push Notifications enabled in Settings › Push Notifications.".into());
                }
            } else if b == "OneSignal" {
                if !setting::onesignal::ENABLED.on(p) || setting::onesignal::APP_ID.is_blank(p) {
                    v.push(push::ERROR_ONESIGNAL_BACKEND.into());
                }
            } else {
                needs_firebase(&mut v);
                if !setting::push::ENABLED.on(p) || !firebase_auth(p) || setting::auth::USERS_COLLECTION.is_blank(p) {
                    v.push("In order to use push notifications, the project must use Firebase Auth and have a Users Collection configured.".into());
                }
            }
            if empty("title") || empty("message") {
                v.push("Trigger Push Notification needs a title and a message.".into());
            }
        }
        "register_push_token" | "unregister_push_token" => {
            if push_export_mode(p).is_none() {
                v.push(format!("{label} needs an enabled and configured push notification backend (Settings › Push Notifications)."));
            }
        }
        "subscribe_push_topic" | "unsubscribe_push_topic" => {
            if push_export_mode(p).is_none() && !crate::setting::app_setting::push::onesignal_push_active(p) {
                v.push(format!("{label} needs an enabled and configured push notification backend (Settings › Push Notifications)."));
            }
            if empty("topic") {
                v.push(format!("{label} needs a topic name."));
            }
        }
        "cancel_scheduled_push" => {
            if push_export_mode(p).is_none() {
                v.push(format!("{label} needs an enabled and configured push notification backend (Settings › Push Notifications)."));
            }
            if empty("notification_id") {
                v.push(format!("{label} needs a notification ID."));
            }
        }
        "onesignal" => {
            if !setting::onesignal::ENABLED.on(p) {
                v.push("OneSignal Add User Action by {owner} cannot be used if OneSignal integration is not enabled.".into());
            }
            if !firebase_auth(p) {
                v.push("OneSignal actions need Firebase Auth: they run in your Firebase project's Cloud Functions, for the signed-in user.".into());
            }
        }
        "stripe_payment" => {
            needs_firebase(&mut v);
            if !setting::stripe::ENABLED.on(p) {
                v.push("Stripe Payment action for {owner} cannot be used if Stripe integration is not enabled.".into());
            }
            if empty("email") {
                v.push("Customer Email (Required) of the Stripe Payment action for {owner} is not set.".into());
            }
        }
        "braintree" => {
            needs_firebase(&mut v);
            if !setting::braintree::ENABLED.on(p) {
                v.push("Braintree Payment action for {owner} cannot be used if Braintree integration is not enabled.".into());
            }
        }
        "razorpay" => {
            needs_firebase(&mut v);
            if !setting::razorpay::ENABLED.on(p) {
                v.push("Razorpay Payment action for {owner} cannot be used if Razorpay integration is not enabled.".into());
            }
        }
        "revenuecat" if !setting::revenuecat::ENABLED.on(p) && !crate::run::local_backend::services(p) => v.push("RevenueCat action for {owner} cannot be used if RevenueCat integration is not enabled.".into()),
        "fullrevenue_present_paywall" | "fullrevenue_present_paywall_if_needed" | "fullrevenue_present_onboarding" | "fullrevenue_resolve_deep_link" | "fullrevenue_create_deep_link" => {
            if !setting::revenuecat::ENABLED.on(p) && !setting::fullrevenue::ENABLED.on(p) {
                v.push("FullRevenue action for {owner} cannot be used if RevenueCat / FullRevenue integration is not enabled.".into());
            }
            if c.kind == "fullrevenue_present_paywall_if_needed" && empty("entitlement") {
                v.push("Entitlement ID of Present Paywall If Needed action for {owner} is not set.".into());
            }
            if c.kind == "fullrevenue_present_onboarding" && empty("placement") {
                v.push("Placement / Onboarding ID of Present Onboarding action for {owner} is not set.".into());
            }
            if c.kind == "fullrevenue_create_deep_link" && empty("route_path") {
                v.push("Route Path of Create Deep Link action for {owner} is not set.".into());
            }
        }
        "admob" => {
            if !setting::admob::ENABLED.on(p) {
                v.push("AdMob action for {owner} cannot be used if AdMob integration is not enabled.".into());
            }
            if empty("ad_unit") {
                v.push("Set AdMob App Keys in the Settings in order to use these actions.".into());
            }
        }
        "gemini" => {
            v.extend(crate::setting::integration::gemini_errors(p).into_iter().map(String::from));
        }
        "ai_agent" | "image_gen" | "video_gen" | "text_to_speech" | "speech_to_text" => {
            needs_firebase(&mut v);
            if c.kind == "ai_agent" && !p.ai_agents.iter().any(|a| a.name == c.get("agent")) {
                v.push(format!("AI agent cloud function not found for agent key: {}", c.get("agent")));
            }
            if c.kind == "speech_to_text" && empty("audio") {
                v.push("STT Agent: no audio input configured for action on agent {owner}".into());
            }
        }
        _ => {}
    }
    v
}

pub fn dart_lines(c: &ActionCall, g: &crate::export::codegen::Gen, out: &str) -> Option<Vec<String>> {
    if !KINDS.contains(&c.kind.as_str()) {
        return None;
    }
    let p = g.project;
    let has_out = !c.output.trim().is_empty();
    let t = |k: &str| text(c, k, p);
    let block = g.in_action_block;
    let set_state = |body: &str| if block { body.to_string() } else { format!("safeSetState(() {{ {body} }});") };
    let page_route = |k: &str| p.page(c.get(k).parse().unwrap_or(0)).map(|x| format!("{}.routeName", g.names.page_class(&x.name)));
    Some(match c.kind.as_str() {
        "create_document" => {
            let Some(col) = collection(p, c.get("collection")).filter(|_| firebase(p)) else { return Some(vec![]) };
            let class = record_class(&col.name);
            let data = create_data(c, col, p);
            let reference = format!("{}Reference", camel(out));
            let parent = c.get("parent").trim();
            let collection_ref = if parent.is_empty() { format!("{class}.collection") } else { format!("{}.collection({})", reference_dart(parent, p), dart_str(&col.name)) };
            let id = c.get("document_id").trim();
            let id = if id.is_empty() { String::new() } else { crate::editor::code::custom::value_dart(id, &param("id", "String", false), p) };
            if !has_out {
                return Some(vec![format!("await {collection_ref}.doc({id}).set({data});")]);
            }
            vec![
                format!("var {reference} = {collection_ref}.doc({id});"),
                format!("await {reference}.set({data});"),
                format!("final {out} = {class}.getDocumentFromData({data}, {reference});"),
            ]
        }
        "update_document" => {
            if !firebase(p) || c.get("document").trim().is_empty() {
                return Some(vec![]);
            }
            let data = match collection(p, c.get("collection")) {
                Some(col) => create_data(c, col, p),
                None => format!("{{{}}}", field_lines(c.get("fields")).iter().map(|(k, val)| format!("{}: {}", dart_str(k), field_value(val, VarType::String, false, p))).collect::<Vec<_>>().join(", ")),
            };
            vec![format!("await {}.update({data});", reference_dart(c.get("document"), p))]
        }
        "delete_document" => {
            if !firebase(p) || c.get("document").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await {}.delete();", reference_dart(c.get("document"), p))]
        }
        "read_document" => {
            if !firebase(p) || c.get("document").trim().is_empty() {
                return Some(vec![format!("dynamic {out};")]);
            }
            let reference = reference_dart(c.get("document"), p);
            match collection(p, c.get("collection")) {
                Some(col) => vec![format!("final {out} = await {}.getDocumentOnce({reference});", record_class(&col.name))],
                None => vec![format!("final {out} = (await {reference}.get()).data();")],
            }
        }
        "query_collection" => {
            let Some(col) = collection(p, c.get("collection")).filter(|_| firebase(p)) else { return Some(vec![format!("dynamic {out};")]) };
            let class = record_class(&col.name);
            let mut query = format!("{class}.collection");
            for (field, op, value) in query_filters(c.get("filter")) {
                let Some(f) = col.fields.iter().find(|x| x.name == field) else { continue };
                match op.as_str() {
                    "is null" => query.push_str(&format!(".where({}, isNull: true)", dart_str(&field))),
                    "is not null" => query.push_str(&format!(".where({}, isNull: false)", dart_str(&field))),
                    "in" => query.push_str(&format!(".where({}, whereIn: {})", dart_str(&field), list_filter_value(&value, f.ty, p))),
                    "not-in" => query.push_str(&format!(".where({}, whereNotIn: {})", dart_str(&field), list_filter_value(&value, f.ty, p))),
                    "array-contains" => query.push_str(&format!(".where({}, arrayContains: {})", dart_str(&field), field_value(&value, f.ty, false, p))),
                    _ => {
                        let method = match op.as_str() { "!=" => "isNotEqualTo", ">" => "isGreaterThan", "<" => "isLessThan", ">=" => "isGreaterThanOrEqualTo", "<=" => "isLessThanOrEqualTo", _ => "isEqualTo" };
                        query.push_str(&format!(".where({}, {method}: {})", dart_str(&field), field_value(&value, f.ty, false, p)));
                    }
                }
            }
            for (field, desc) in parse_order(c.get("order")) {
                query.push_str(&format!(".orderBy({}, descending: {desc})", dart_str(&field)));
            }
            if let Some(n) = c.get("limit").trim().parse::<i64>().ok().filter(|n| *n > 0) { query.push_str(&format!(".limit({n})")); }
            let docs = format!("(await {query}.get()).docs.map((d) => {class}.getDocumentFromData(d.data() as Map<String, dynamic>, d.reference)).toList()");
            if c.get("single") == "true" { vec![format!("final {out}List = {docs};"), format!("final {out} = {out}List.isEmpty ? null : {out}List.first;")] }
            else { vec![format!("final {out} = {docs};")] }
        }
        "firebase_remote_config_fetch" => {
            if !firebase(p) {
                return Some(vec![]);
            }
            if has_out {
                vec![format!("final {out} = await FirebaseRemoteConfig.instance.fetchAndActivate();")]
            } else {
                vec!["await FirebaseRemoteConfig.instance.fetchAndActivate();".into()]
            }
        }
        "supabase_signed_url" => {
            if !supabase(p) || c.get("path").trim().is_empty() {
                return Some(vec![]);
            }
            let mut args = vec![t("path")];
            let expires = c.get("expires_in").trim();
            if !expires.is_empty() {
                let exp = if expires.starts_with("{{") {
                    crate::editor::code::custom::value_dart(expires, &param("expires_in", "int", false), p)
                } else {
                    expires.parse::<i64>().unwrap_or(3600).max(1).to_string()
                };
                args.push(format!("expiresIn: {exp}"));
            }
            let bucket = c.get("bucket").trim();
            if !bucket.is_empty() {
                args.push(format!("bucket: {}", t("bucket")));
            }
            let call = format!("await SupaFlow.signedUrl({})", args.join(", "));
            if has_out { vec![format!("final {out} = {call};")] } else { vec![format!("{call};")] }
        }
        "insert_row" | "update_row" | "delete_row" | "query_rows" => {
            let Some(tb) = table(p, c.get("table")).filter(|_| supabase(p)) else { return Some(vec![]) };
            let class = format!("{}Table", pascal(&tb.name));
            let data = || format!("{{{}}}", field_lines(c.get("fields")).iter().filter_map(|(k, val)| tb.fields.iter().find(|f| f.name == *k).map(|f| format!("{}: {}", dart_str(k), field_value(val, f.ty, f.is_list, p)))).collect::<Vec<_>>().join(", "));
            let filter = filter_dart(c.get("filter"), tb, p);
            match c.kind.as_str() {
                "insert_row" => vec![if has_out { format!("final {out} = await {class}().insert({});", data()) } else { format!("await {class}().insert({});", data()) }],
                "update_row" => match filter {
                    Some(f) if has_out => vec![format!("final {out} = await {class}().update(data: {}, matchingRows: (rows) => rows.{f}, returnRows: true,);", data())],
                    Some(f) => vec![format!("await {class}().update(data: {}, matchingRows: (rows) => rows.{f},);", data())],
                    None => vec![],
                },
                "delete_row" => match filter {
                    Some(f) if has_out => vec![format!("final {out} = await {class}().delete(matchingRows: (rows) => rows.{f}, returnRows: true,);")],
                    Some(f) => vec![format!("await {class}().delete(matchingRows: (rows) => rows.{f},);")],
                    None => vec![],
                },
                _ => {
                    let orders = parse_order(c.get("order"));
                    let mut chain = String::new();
                    if let Some(f) = filter {
                        chain.push('.');
                        chain.push_str(&f);
                    }
                    for (field, desc) in &orders {
                        chain.push_str(&format!(".order({}, ascending: {})", dart_str(field), !desc));
                    }
                    let query = format!("(q) => q{chain}");
                    let single = c.get("single") == "true";
                    let limit = if single { Some(1) } else { c.get("limit").trim().parse::<i64>().ok().filter(|n| *n > 0) };
                    let limit = limit.map(|n| format!(" limit: {n},")).unwrap_or_default();
                    let call = format!("await {class}().queryRows(queryFn: {query},{limit})");
                    if single {
                        vec![
                            format!("final {out}List = {call};"),
                            format!("final {out} = {out}List.isEmpty ? null : {out}List.first;"),
                        ]
                    } else {
                        vec![format!("final {out} = {call};")]
                    }
                }
            }
        }
        "sqlite_query" => {
            if !crate::setting::integration::sqlite::exported(p) || c.get("query").trim().is_empty() {
                return Some(vec![]);
            }
            let sql = c.get("query").trim();
            let method = if crate::setting::integration::sqlite::reads(sql) { "read" } else { "write" };
            let (bound_sql, args) = sqlite_bound(sql, p);
            let call = if args.is_empty() {
                format!("await SQLiteManager.instance.{method}({})", dart_str(&bound_sql))
            } else {
                format!("await SQLiteManager.instance.{method}({}, [{}])", dart_str(&bound_sql), args.join(", "))
            };
            if method == "read" && has_out {
                vec![format!("final {out} = {call};")]
            } else {
                vec![format!("{call};")]
            }
        }
        "sqlite_run_query" => {
            if !crate::setting::integration::sqlite::exported(p) {
                return Some(vec![]);
            }
            let Some((q, read)) = crate::setting::integration::sqlite::named_query(p, c.get("query")) else { return Some(vec![]) };
            let args: Vec<String> = q.variables.iter().filter_map(|r| {
                let (name, ty, list, nullable) = crate::setting::integration::sqlite::row_of(r);
                if name.trim().is_empty() { return None; }
                let value = c.get(&format!("arg:{name}")).trim();
                if value.is_empty() && nullable && !list { return None; }
                let parameter = crate::editor::code::custom::Parameter { name: name.clone(), ty: crate::setting::integration::sqlite::dart_type(&ty).to_string(), is_list: list, nullable };
                Some(format!("{}: {}", crate::action::ident(&name), crate::editor::code::custom::value_dart(value, &parameter, p)))
            }).collect();
            let call = format!("await SQLiteManager.instance.{}({})", crate::action::ident(&q.name), args.join(", "));
            if read && has_out { vec![format!("final {out} = {call};")] } else { vec![format!("{call};")] }
        }
        "refresh_database_request" => {
            let Some(n) = node(p, c.get("widget")).filter(|n| n.inspector.backend.is_some()) else { return Some(vec![]) };
            vec![set_state(&format!("{refresh_backend_request}('{}');", n.id, refresh_backend_request = g.names.refresh_backend_request))]
        }
        "algolia_search" => {
            if !setting::algolia::ENABLED.on(p) || c.get("index").trim().is_empty() {
                return Some(vec![]);
            }
            let max = c.get("max").trim().parse::<i64>().unwrap_or(20).max(1);
            vec![format!("final {out} = await {algolia_search}(index: {}, term: {}, maxResults: {max},).onError((_, __) => []);", dart_str(c.get("index").trim()), t("term"), algolia_search = g.names.algolia_search)]
        }
        "simple_search" if !c.get("fields").trim().is_empty() && (crate::core::bindings::bound(c.get("list")).is_some() || !c.get("collection").trim().is_empty()) => {
            let terms = c.get("fields").split(',').map(str::trim).filter(|f| !f.is_empty())
                .map(|f| format!("((e as dynamic)[{}] ?? '').toString()", dart_str(f))).collect::<Vec<_>>().join(", ");
            let list = if crate::core::bindings::bound(c.get("list")).is_some() {
                format!("(({}) as List? ?? const [])", crate::editor::code::custom::value_dart(c.get("list").trim(), &param("list", "dynamic", false), p))
            } else {
                let class = crate::action::export::record_class(c.get("collection").trim());
                format!("(await {class}.collection.get()).docs.map((d) => {class}.getDocumentFromData(d.data() as Map<String, dynamic>, d.reference)).toList()")
            };
            vec![format!("final {out} = TextSearch({list}.map((e) => TextSearchItem.fromTerms(e, [{terms}])).toList(),).search({}).map((r) => r.object).toList();", t("term"))]
        }
        "simple_search" if crate::core::bindings::bound(c.get("list")).is_some() => {
            let items = format!("(({}) as List? ?? const []).map((e) => e.toString())", crate::editor::code::custom::value_dart(c.get("list").trim(), &param("list", "dynamic", false), p));
            vec![format!("final {out} = TextSearch({items}.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search({}).map((r) => r.object).toList();", t("term"))]
        }
        "simple_search" => {
            let Some(list) = p.app_state.iter().find(|x| x.name == c.get("list") && x.is_list) else { return Some(vec![]) };
            let items = if list.ty == VarType::String { crate::export::codegen::app_state_value(&camel(&list.name)) } else { format!("{}.map((e) => e.toString())", crate::export::codegen::app_state_value(&camel(&list.name))) };
            vec![format!("final {out} = TextSearch({items}.map((str) => TextSearchItem.fromTerms(str, [str])).toList(),).search({}).map((r) => r.object).toList();", t("term"))]
        }
        kind if AUTH.contains(&kind) => {
            if auth_type(p).is_none() {
                return Some(vec![]);
            }
            let supa = auth_type(p) == Some("Supabase");
            if auth_type(p) == Some("Appwrite") && !crate::setting::integration::appwrite::supports(kind, c.get("provider")) {
                return Some(vec![]);
            }
            let go = |k: &str| page_route(k).map(|r| format!("context.goNamed({r});"));
            let mut v: Vec<String> = match kind {
                "login" => {
                    let call = match c.get("provider") {
                        "Google" => "await authManager.signInWithGoogle(context)".to_string(),
                        "Apple" => "await authManager.signInWithApple(context)".into(),
                        "Anonymous" => "await authManager.signInAnonymously(context)".into(),
                        "GitHub" => "await authManager.signInWithGithub(context)".into(),
                        "JWT Token" if supa => return Some(vec![]),
                        "JWT Token" => format!("await authManager.signInWithJwtToken(context, {})", t("password")),
                        _ => format!("await authManager.signInWithEmail(context, {}, {},)", t("email"), t("password")),
                    };
                    vec![format!("final user = {call};"), "if (user == null) { return; }".into()]
                }
                "logout" => vec!["await authManager.signOut();".into()],
                "create_account" => vec![
                    format!("if ({} != {}) {{ showSnackbar(context, 'Passwords don\\'t match!',); return; }}", grouped(&t("password")), grouped(&t("confirm"))),
                    format!("final user = await authManager.createAccountWithEmail(context, {}, {},);", t("email"), t("password")),
                    "if (user == null) { return; }".into(),
                ],
                "reset_password" => vec![
                    format!("if ({}.isEmpty) {{ showSnackbar(context, 'Email required!',); return; }}", grouped(&t("email"))),
                    format!("await authManager.resetPassword(email: {}, context: context,);", t("email")),
                ],
                "phone_sign_in" => {
                    let next = page_route("verify_page").map(|r| format!(" context.goNamed({r});")).unwrap_or_default();
                    vec![
                        format!("final phoneNumberVal = {};", t("phone")),
                        "if (phoneNumberVal.isEmpty || !phoneNumberVal.startsWith('+')) { showSnackbar(context, 'Phone Number is required and has to start with +.',); return; }".into(),
                        format!("await authManager.beginPhoneAuth(context: context, phoneNumber: phoneNumberVal, onCodeSent: (context) async {{{next} }},);"),
                    ]
                }
                "verify_sms_code" => vec![
                    format!("final smsCodeVal = {};", t("code")),
                    "if (smsCodeVal.isEmpty) { showSnackbar(context, 'Enter SMS verification code.',); return; }".into(),
                    "final phoneVerifiedUser = await authManager.verifySmsCode(context: context, smsCode: smsCodeVal,);".into(),
                    "if (phoneVerifiedUser == null) { return; }".into(),
                ],
                "update_email" => vec![format!("await authManager.updateEmail(email: {}, context: context,);", t("email"))],
                "update_password" => vec![format!("await authManager.updatePassword(newPassword: {}, context: context,);", t("password"))],
                "send_email_verification" => vec!["await authManager.sendEmailVerification();".into()],
                _ if supa => return Some(vec![]),
                _ => vec!["await authManager.deleteUser(context);".into()],
            };
            if !matches!(kind, "phone_sign_in" | "reset_password" | "update_email" | "update_password" | "delete_user") {
                if let Some(g) = go("then") {
                    v.push(g);
                }
            }
            if matches!(kind, "update_email") && !block {
                v.push("safeSetState(() {});".into());
            }
            if v.iter().any(|l| l.starts_with("final ")) {
                v.insert(0, "{".into());
                v.push("}".into());
            }
            v
        }
        "expand_image" => {
            if c.get("image").trim().is_empty() {
                return Some(vec![]);
            }
            let url = t("image");
            vec![format!("await Navigator.push(context, PageRouteBuilder(pageBuilder: (_, __, ___) => {expanded_image_view}(image: Image.network({}, fit: BoxFit.contain,), allowRotation: false, tag: {url}, useHeroAnimation: true,), transitionsBuilder: (_, animation, __, child) => FadeTransition(opacity: animation, child: child),),);", crate::setting::platform_settings::web_image_url(g.project, &url), expanded_image_view = g.names.expanded_image_view)]
        }
        "map_launcher" => vec![format!("await launchMap(location: LatLng({}, {}), title: {},);", number(c, "latitude", p, 0.0), number(c, "longitude", p, 0.0), t("title"))],
        "tab_bar" => {
            let Some(n) = node(p, c.get("widget")).filter(|n| n.kind == Kind::TabBar) else { return Some(vec![]) };
            let index = c.get("index").trim().parse::<i64>().unwrap_or(0).max(0);
            vec![format!("{animate_tab}('{}', {index});", n.id, animate_tab = g.names.animate_tab)]
        }
        "clear_text_fields" | "reset_form_fields" | "set_form_field" | "multiselect" => {
            if block {
                return Some(vec![]);
            }
            let fields: Vec<u64> = match c.kind.as_str() {
                "clear_text_fields" if c.get("widget").trim().is_empty() => owner_widgets(g, TEXT_FIELDS),
                "reset_form_fields" => owner_widgets(g, crate::action::FORM_FIELDS),
                _ => node(p, c.get("widget")).map(|n| vec![n.id]).unwrap_or_default(),
            };
            let mut body = vec![];
            for id in fields {
                let Some(n) = crate::studio::find_node(p, id) else { continue };
                let bump = format!("_values['{id}#'] = ((_values['{id}#'] as int?) ?? 0) + 1;");
                match c.kind.as_str() {
                    "clear_text_fields" => body.push(format!("_values['{id}'] = ''; {bump}")),
                    "reset_form_fields" => body.push(if TEXT_FIELDS.contains(&n.kind) { format!("_values.remove('{id}'); {bump}") } else { format!("_values.remove('{id}');") }),
                    "multiselect" => {
                        if !matches!(n.kind, Kind::CheckboxGroup | Kind::ChoiceChips) { continue }
                        let all = if c.get("action") == "Clear All" { "<String>[]".to_string() } else { format!("<String>[{}]", n.props.options().iter().map(|o| dart_str(o)).collect::<Vec<_>>().join(", ")) };
                        body.push(format!("_values['{id}'] = {all};"));
                    }
                    _ => {
                        let value = c.get("value");
                        let v = match n.kind {
                            Kind::Checkbox | Kind::Switch => field_value(value, VarType::Boolean, false, p),
                            Kind::Slider | Kind::RatingBar => field_value(value, VarType::Double, false, p),
                            Kind::CountController => field_value(value, VarType::Integer, false, p),
                            Kind::CheckboxGroup | Kind::ChoiceChips => field_value(value, VarType::String, true, p),
                            _ => text(c, "value", p),
                        };
                        body.push(if TEXT_FIELDS.contains(&n.kind) { format!("_values['{id}'] = {v}; {bump}") } else { format!("_values['{id}'] = {v};") });
                    }
                }
            }
            if body.is_empty() { vec![] } else { vec![format!("safeSetState(() {{ {} }});", body.join(" "))] }
        }
        "color_picker" => {
            let initial = crate::editor::code::custom::value_dart(c.get("initial"), &param("initial", "Color", false), p);
            vec![format!("final {out} = await showFFColorPicker(context, currentColor: {initial}, showRecentColors: true, allowOpacity: true, textColor: {primary_text}, secondaryTextColor: {secondary_text}, backgroundColor: {background}, primaryButtonBackgroundColor: {primary}, primaryButtonTextColor: Colors.white, primaryButtonBorderColor: Colors.transparent, displayAsBottomSheet: isMobileWidth(context),);", primary_text = crate::export::codegen::theme_color("primaryText"), secondary_text = crate::export::codegen::theme_color("secondaryText"), background = crate::export::codegen::theme_color("secondaryBackground"), primary = crate::export::codegen::theme_color("primary"))]
        }
        "walkthrough" => {
            let tours = crate::setting::visual::tours(p);
            let Some(tour) = tours.iter().find(|x| x.name == c.get("tour")).or_else(|| tours.first()) else { return Some(vec![]) };
            let name = camel(&tour.name);
            match c.get("action") {
                "Next" => vec![format!("{walkthrough_controllers}['{name}']?.next();", walkthrough_controllers = g.names.walkthrough_controllers)],
                "Skip" => vec![format!("{walkthrough_controllers}['{name}']?.skip();", walkthrough_controllers = g.names.walkthrough_controllers)],
                _ => vec![format!("{walkthrough_controllers}['{name}'] = create{}Walkthrough(context);", pascal(&tour.name), walkthrough_controllers = g.names.walkthrough_controllers), format!("{walkthrough_controllers}['{name}']?.show(context: context);", walkthrough_controllers = g.names.walkthrough_controllers)],
            }
        }
        "google_map" => {
            let Some(n) = node(p, c.get("widget")).filter(|n| n.kind == Kind::GoogleMap) else { return Some(vec![]) };
            vec![format!("await {move_google_map}('{}', LatLng({}, {}), zoom: {},);", n.id, number(c, "latitude", p, 0.0), number(c, "longitude", p, 0.0), number(c, "zoom", p, 12.0), move_google_map = g.names.move_google_map)]
        }
        "update_text_scaling" => vec![format!("setTextScaleFactorSetting(context, {});", number(c, "factor", p, 1.0))],
        "update_app_badge_count" => vec![format!("if (isiOS) {{ FlutterAppBadger.updateBadgeCount({}); }}", crate::editor::code::custom::value_dart(c.get("count").trim(), &param("count", "int", false), p))],
        "download_file" => {
            if c.get("url").trim().is_empty() || c.get("filename").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await downloadFile(filename: {}, url: {},);", t("filename"), t("url"))]
        }
        "firebase_analytics" => {
            if !firebase(p) || c.get("event").trim().is_empty() {
                return Some(vec![]);
            }
            let parameters: Vec<String> = c.params.iter().filter_map(|(k, _)| k.strip_prefix("param:").map(|name| format!("{}: {}", dart_str(name), text(c, k, p)))).collect();
            if parameters.is_empty() { vec![format!("logFirebaseEvent({});", dart_str(c.get("event").trim()))] }
            else { vec![format!("logFirebaseEvent({}, parameters: {{{}}});", dart_str(c.get("event").trim()), parameters.join(", "))] }
        }
        "appwrite_create_document" => {
            let collection = c.get("collection").trim();
            if !appwrite(p) || collection.is_empty() {
                return Some(vec![]);
            }
            let class = format!("{}Table", pascal(collection));
            let data = appwrite_data(c, p);
            let call = if c.get("document_id").trim().is_empty() {
                format!("await {class}().insert({data})")
            } else {
                format!("await {class}().insert({data}, documentId: {})", appwrite_id(c, "document_id", p))
            };
            if has_out { vec![format!("final {out} = {call};")] } else { vec![format!("{call};")] }
        }
        "appwrite_read_document" => {
            let collection = c.get("collection").trim();
            if !appwrite(p) || collection.is_empty() || c.get("document").trim().is_empty() {
                return Some(vec![]);
            }
            let class = format!("{}Table", pascal(collection));
            vec![format!("final {out} = await {class}().read({});", appwrite_id(c, "document", p))]
        }
        "appwrite_update_document" => {
            let collection = c.get("collection").trim();
            if !appwrite(p) || collection.is_empty() || c.get("document").trim().is_empty() || field_lines(c.get("fields")).is_empty() {
                return Some(vec![]);
            }
            let class = format!("{}Table", pascal(collection));
            vec![format!("await {class}().update({}, {});", appwrite_id(c, "document", p), appwrite_data(c, p))]
        }
        "appwrite_delete_document" => {
            let collection = c.get("collection").trim();
            if !appwrite(p) || collection.is_empty() || c.get("document").trim().is_empty() {
                return Some(vec![]);
            }
            let class = format!("{}Table", pascal(collection));
            vec![format!("await {class}().delete({});", appwrite_id(c, "document", p))]
        }
        "appwrite_query_collection" => {
            let collection = c.get("collection").trim();
            if !appwrite(p) || collection.is_empty() {
                return Some(vec![]);
            }
            let class = format!("{}Table", pascal(collection));
            let mut queries = appwrite_queries(c, p);
            for (field, desc) in parse_order(c.get("order")) {
                let method = if desc { "orderDesc" } else { "orderAsc" };
                queries.push(format!("AppwriteFilters.{method}({})", dart_str(&field)));
            }
            let limit = c.get("limit").trim().parse::<i64>().ok().filter(|n| *n > 0).map(|n| format!(", limit: {n}")).unwrap_or_default();
            let single = c.get("single") == "true";
            let limit = if single && limit.is_empty() { ", limit: 1".to_string() } else { limit };
            let rows = format!("await {class}().queryRows(queries: [{}]{limit})", queries.join(", "));
            if single {
                vec![format!("final {out}List = {rows};"), format!("final {out} = {out}List.isEmpty ? null : {out}List.first;")]
            } else {
                vec![format!("final {out} = {rows};")]
            }
        }
        "appwrite_upload_file" => {
            if !appwrite(p) || c.get("path").trim().is_empty() {
                return Some(vec![]);
            }
            let bucket = c.get("bucket").trim();
            let bucket = if bucket.is_empty() { String::new() } else { format!(", bucketId: {}", text(c, "bucket", p)) };
            vec![format!("final {out} = await AppwriteBackend.uploadFile({}{bucket});", t("path"))]
        }
        "appwrite_delete_file" => {
            if !appwrite(p) || c.get("file_id").trim().is_empty() {
                return Some(vec![]);
            }
            let raw = c.get("file_id").trim();
            let target = appwrite_id(c, "file_id", p);
            if raw.starts_with("http://") || raw.starts_with("https://") || raw.contains("/storage/buckets/") {
                vec![format!("await AppwriteBackend.deleteFileByUrl({target});")]
            } else {
                let bucket = c.get("bucket").trim();
                let bucket = if bucket.is_empty() { String::new() } else { format!(", bucketId: {}", text(c, "bucket", p)) };
                vec![format!("await AppwriteBackend.deleteFile({target}{bucket});")]
            }
        }
        "appwrite_function_call" => {
            if !appwrite(p) || c.get("function_id").trim().is_empty() {
                return Some(vec![]);
            }
            let mut args = vec![t("function_id")];
            if !c.get("body").trim().is_empty() {
                args.push(format!("body: {}", t("body")));
            }
            if c.get("async") == "true" {
                args.push("xasync: true".into());
            }
            let call = format!("await AppwriteBackend.executeFunction({})", args.join(", "));
            if has_out { vec![format!("final {out} = {call};")] } else { vec![format!("{call};")] }
        }
        "upload_save_media" => {
            if !media_to_firebase(p) && !supabase(p) && !appwrite(p) {
                return Some(vec![]);
            }
            let max = c.get("max_width").trim().parse::<f64>().ok().filter(|w| *w > 0.0).map(|w| format!("maxWidth: {w:.2}, ")).unwrap_or_default();
            let (photo, video) = match c.get("media") { "Video" => (false, true), "Image or Video" => (true, true), _ => (true, false) };
            let select = match c.get("source") {
                "Camera" => format!("selectMedia({max}isVideo: {video}, mediaSource: MediaSource.camera, multiImage: false,)"),
                "Gallery" => format!("selectMedia({max}isVideo: {}, mediaSource: MediaSource.{}, multiImage: false,)", video && !photo, if video && !photo { "videoGallery" } else { "photoGallery" }),
                _ => format!("selectMediaWithSourceBottomSheet(context: context, {max}allowPhoto: {photo}, allowVideo: {video},)"),
            };
            let upload = if media_to_firebase(p) {
                "(await Future.wait(selectedMedia.map((m) async => await uploadData(m.storagePath, m.bytes),),)).where((u) => u != null).map((u) => u!).toList()".to_string()
            } else if supabase_uploads(p) {
                if setting::supabase::BUCKET.is_blank(p) {
                    return Some(vec![]);
                }
                format!("await uploadSupabaseStorageFiles(bucketName: {}, selectedFiles: selectedMedia,)", dart_str(setting::supabase::BUCKET.get(p).trim()))
            } else {
                "(await Future.wait(selectedMedia.map((m) async => await AppwriteBackend.uploadBytes(m.bytes, m.storagePath.split('/').last),),)).toList()".to_string()
            };
            let rule = c.get(crate::editor::property::form_validation::KEEP).trim().parse::<u64>().ok().filter(|_| !block);
            let keep = match rule {
                _ if block => format!(" {uploaded_file_urls}['{out}'] = {out};", uploaded_file_urls = g.names.uploaded_file_urls),
                Some(id) => format!(" safeSetState(() {{ {uploaded_file_urls}['{out}'] = {out}; _values['{id}'] = {out}; }});", uploaded_file_urls = g.names.uploaded_file_urls),
                None => format!(" safeSetState(() => {uploaded_file_urls}['{out}'] = {out});", uploaded_file_urls = g.names.uploaded_file_urls),
            };
            vec![
                format!("String {out} = '';"),
                "{".into(),
                format!("final selectedMedia = await {select};"),
                "if (selectedMedia != null && selectedMedia.every((m) => validateFileFormat(m.storagePath, context))) {".into(),
                "  showUploadMessage(context, 'Uploading file...', showLoading: true,);".into(),
                "  var downloadUrls = <String>[];".into(),
                format!("  try {{ downloadUrls = {upload}; }} finally {{ ScaffoldMessenger.of(context).hideCurrentSnackBar(); }}"),
                format!("  if (downloadUrls.length == selectedMedia.length) {{ {out} = downloadUrls.first;{keep} showUploadMessage(context, 'Success!',); }} else {{ showUploadMessage(context, 'Failed to upload data',); return; }}"),
                "}".into(),
                "}".into(),
            ]
        }
        "clear_uploaded_data" if !media_to_firebase(p) && !supabase(p) && !appwrite(p) => vec![],
        "clear_uploaded_data" => vec![set_state(&g.names.apply("«uploaded_file_urls».clear();"))],
        "start_audio_recording" => vec![g.names.apply("«audio_recorder» ??= AudioRecorder();"), g.names.apply("await startAudioRecording(context, audioRecorder: «audio_recorder»!,);")],
        "stop_audio_recording" => vec![
            format!("String? {out};"),
            format!("await stopAudioRecording(audioRecorder: {audio_recorder}, audioName: 'recordedFileBytes', onRecordingComplete: (audioFilePath, audioBytes) {{ {out} = audioFilePath; {recorded_audio} = audioBytes; }},);", audio_recorder = g.names.audio_recorder, recorded_audio = g.names.recorded_audio),
        ],
        "trigger_push_notification" => {
            if crate::run::local_backend::simulates_push(p) {
                return Some(vec![format!("await LocalBackend.simulatedPush(context, {}, {});", t("title"), t("message"))]);
            }
            let Some(mode) = push_export_mode(p) else {
                return Some(vec![]);
            };
            let page = p.page(c.get("page").parse().unwrap_or(0)).map(|x| pascal(&x.name)).unwrap_or_default();
            let users_raw = c.get("users").trim();
            let image = c.get("image_url").trim();
            let image_arg = if image.is_empty() { String::new() } else { format!(" notificationImageUrl: {},", t("image_url")) };
            match mode {
                PushExportMode::FirebaseFull => {
                    let user_refs = if users_raw.is_empty() {
                        "const []".to_string()
                    } else if users_raw.starts_with("{{") || crate::editor::code::custom::decode(users_raw).is_some() {
                        let expr = crate::editor::code::custom::value_dart(users_raw, &param("users", "dynamic", false), p);
                        format!("((v) => v is Iterable ? v.whereType<DocumentReference>().toList() : v is DocumentReference ? <DocumentReference>[v] : const <DocumentReference>[])({expr})")
                    } else {
                        let refs: Vec<String> = users_raw.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| format!("FirebaseFirestore.instance.doc({})", dart_str(s))).collect();
                        if refs.is_empty() { "const []".to_string() } else { format!("[{}]", refs.join(", ")) }
                    };
                    vec![crate::setting::app_setting::push::with_schedule(p, c, format!("triggerPushNotification(notificationTitle: {}, notificationText: {},{image_arg} notificationSound: 'default', userRefs: {user_refs}, initialPageName: {}, parameterData: {{}},);", t("title"), t("message"), dart_str(&page)))]
                }
                PushExportMode::FirebaseFcmOnly | PushExportMode::Supabase | PushExportMode::Appwrite => {
                    let user_ids = if users_raw.is_empty() {
                        "const <String>[]".to_string()
                    } else if users_raw.starts_with("{{") || crate::editor::code::custom::decode(users_raw).is_some() {
                        let expr = crate::editor::code::custom::value_dart(users_raw, &param("users", "dynamic", false), p);
                        format!("((v) => v is Iterable ? v.map((e) => e.toString()).toList() : v != null && v.toString().isNotEmpty ? <String>[v.toString()] : const <String>[])({expr})")
                    } else {
                        let ids: Vec<String> = users_raw.split(',').map(str::trim).filter(|s| !s.is_empty()).map(dart_str).collect();
                        if ids.is_empty() { "const <String>[]".to_string() } else { format!("<String>[{}]", ids.join(", ")) }
                    };
                    vec![crate::setting::app_setting::push::with_schedule(
                        p,
                        c,
                        format!(
                            "await AppPushService.triggerPushNotification(notificationTitle: {}, notificationText: {},{image_arg} userIds: {user_ids}, initialPageName: {},);",
                            t("title"),
                            t("message"),
                            dart_str(&page),
                        ),
                    )]
                }
            }
        }
        "register_push_token" => {
            if push_export_mode(p).is_none() {
                return Some(vec![]);
            }
            let ask = c.get("ask_permission").trim() != "false";
            let topic_arg = if c.get("topic").trim().is_empty() {
                String::new()
            } else {
                format!(", topic: {}", t("topic"))
            };
            let call = format!("await AppPushService.registerDeviceToken(askPermission: {ask}{topic_arg})");
            if has_out { vec![format!("final {out} = {call};")] } else { vec![format!("{call};")] }
        }
        "unregister_push_token" => {
            if push_export_mode(p).is_none() {
                return Some(vec![]);
            }
            vec!["await AppPushService.unregisterDeviceToken();".into()]
        }
        "subscribe_push_topic" => {
            if push_export_mode(p).is_none() || c.get("topic").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await AppPushService.subscribeToTopic({});", t("topic"))]
        }
        "unsubscribe_push_topic" => {
            if push_export_mode(p).is_none() || c.get("topic").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await AppPushService.unsubscribeFromTopic({});", t("topic"))]
        }
        "cancel_scheduled_push" => {
            if push_export_mode(p).is_none() || c.get("notification_id").trim().is_empty() {
                return Some(vec![]);
            }
            vec![format!("await AppPushService.cancelScheduledNotification({});", t("notification_id"))]
        }
        _ => return integration_lines(c, p, out),
    })
}

fn grouped(e: &str) -> String {
    if e.contains("??") || e.contains(" : ") { format!("({e})") } else { e.to_string() }
}

fn query_filters(text: &str) -> Vec<(String, String, String)> {
    text.lines().filter_map(|l| {
        let line = l.trim();
        let end = line.find(|c: char| c.is_whitespace() || "=!<>".contains(c)).unwrap_or(line.len());
        let field = line[..end].trim();
        if field.is_empty() {
            return None;
        }
        let rest = line[end..].trim_start();
        let lower = rest.to_ascii_lowercase();
        if lower == "is not null" {
            return Some((field.to_string(), "is not null".into(), String::new()));
        }
        if lower == "is null" {
            return Some((field.to_string(), "is null".into(), String::new()));
        }
        for op in ["!=", ">=", "<=", "==", "=", ">", "<"] {
            if let Some(after) = rest.strip_prefix(op) {
                return Some((field.to_string(), op.to_string(), after.trim().to_string()));
            }
        }
        for (raw, canonical) in [("array-contains", "array-contains"), ("array contains", "array-contains"), ("not-in", "not-in"), ("not in", "not-in"), ("in", "in")] {
            if lower.starts_with(raw) && rest[raw.len()..].chars().next().is_some_and(char::is_whitespace) {
                return Some((field.to_string(), canonical.into(), rest[raw.len()..].trim().to_string()));
            }
        }
        None
    }).collect()
}

fn sqlite_bound(sql: &str, p: &Project) -> (String, Vec<String>) {
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len());
    let mut args = vec![];
    let mut i = 0;
    let mut last = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            let mut j = i + 2;
            let mut depth = 0usize;
            let mut in_str = false;
            let mut escape = false;
            let mut end = None;
            while j < bytes.len() {
                let b = bytes[j];
                if in_str {
                    if escape {
                        escape = false;
                    } else if b == b'\\' {
                        escape = true;
                    } else if b == b'"' {
                        in_str = false;
                    }
                } else if b == b'"' {
                    in_str = true;
                } else if b == b'{' {
                    depth += 1;
                } else if b == b'}' {
                    if depth > 0 {
                        depth -= 1;
                    } else if j + 1 < bytes.len() && bytes[j + 1] == b'}' {
                        end = Some(j + 2);
                        break;
                    }
                }
                j += 1;
            }
            if let Some(close) = end {
                let token = &sql[i..close];
                let quoted = i > last && close < bytes.len() && matches!(bytes[i - 1], b'\'' | b'"') && bytes[close] == bytes[i - 1];
                let replace_start = if quoted { i - 1 } else { i };
                let replace_end = if quoted { close + 1 } else { close };
                out.push_str(&sql[last..replace_start]);
                out.push('?');
                args.push(crate::editor::code::custom::value_dart(token, &param("arg", "dynamic", false), p));
                last = replace_end;
                i = replace_end;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&sql[last..]);
    (out, args)
}

fn create_data(c: &ActionCall, col: &DataType, p: &Project) -> String {
    let args: Vec<String> = field_lines(c.get("fields")).iter().filter_map(|(k, val)| col.fields.iter().find(|f| f.name == *k).map(|f| format!("{}: {}", record_field(&f.name), field_value(val, f.ty, f.is_list, p)))).collect();
    format!("create{}Data({})", record_class(&col.name), if args.is_empty() { String::new() } else { format!("{},", args.join(", ")) })
}

pub fn record_field(name: &str) -> String {
    let n = camel(name);
    if matches!(n.as_str(), "reference" | "snapshotData" | "collection" | "hashCode" | "runtimeType") { format!("{n}Field") } else { n }
}

fn reference_dart(value: &str, p: &Project) -> String {
    let v = value.trim();
    if v.starts_with("{{") {
        crate::editor::code::custom::value_dart(v, &param("document", "dynamic", false), p)
    } else {
        format!("FirebaseFirestore.instance.doc({})", dart_str(v))
    }
}
