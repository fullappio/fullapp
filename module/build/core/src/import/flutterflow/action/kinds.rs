//! The kinds of actions `Reader::action` doesn't read itself: each FlutterFlow action (`<kind>: {…}` in the archive)
//! as the catalogue's action (crate::action::CATALOG) with its settings, or several when FlutterFlow's does more
//! (Validate Form stops the flow on an invalid form, Clear Text Fields clears several fields).

use super::*;

/// The last key of a key path (`{keyPath: [{key: …}]}`) or a reference (`{key: …}`).
fn path_key(v: Option<&Value>) -> Option<String> {
    let v = v?;
    if let Some(Value::Array(path)) = v.get("keyPath") { return path.last().and_then(|k| text_of(k, "key")).filter(|k| !k.is_empty()); }
    text_of(v, "key").filter(|k| !k.is_empty())
}

/// FlutterFlow's permission types as the catalogue names them (`crate::setting::project_setup::permission::model::PERMISSION_NAMES`).
fn permission(kind: &str) -> &'static str {
    match kind {
        "CAMERA" => "Camera", "MICROPHONE" => "Microphone", "PHOTO_LIBRARY" | "PHOTOS" => "Photo Library", "LOCATION" => "Location",
        "BACKGROUND_LOCATION" | "LOCATION_ALWAYS" => "Background Location", "CONTACTS" => "Contacts", "CALENDAR" => "Calendar",
        "BLUETOOTH" => "Bluetooth", "NOTIFICATIONS" | "NOTIFICATION" => "Notifications", "PHOTO_LIBRARY_ADD" => "Photo Library Add",
        "SPEECH_RECOGNITION" | "SPEECH" => "Speech Recognition", "MOTION" | "SENSORS" => "Motion", "FACE_ID" => "Face ID",
        "APP_TRACKING" | "APP_TRACKING_TRANSPARENCY" => "App Tracking", "STORAGE" => "Storage", "MEDIA_VIDEO" | "VIDEOS" => "Media Video",
        "MEDIA_AUDIO" | "AUDIO" => "Media Audio", "EXACT_ALARMS" | "SCHEDULE_EXACT_ALARM" => "Exact Alarms",
        _ => "Camera",
    }
}

impl Reader<'_> {
    /// A widget's id by its key.
    fn widget_id(&self, key: Option<String>) -> Option<u64> {
        key.and_then(|k| self.keys.widgets.get(&k).copied())
    }

    /// The widgets of `kind` of the page or component whose actions are read.
    fn owner_widgets(&self, owner: Owner, kinds: &[Kind]) -> Vec<u64> {
        // A page's body and slots (its AppBar's, FAB's and drawers' widgets: `Page::slots`).
        let roots: Vec<&Node> = match owner {
            Owner::Page(id) => self.project.pages.iter().find(|p| p.id == id).map(|p| std::iter::once(&p.root).chain(p.slots()).collect()).unwrap_or_default(),
            Owner::Component(id) => self.project.components.iter().find(|c| c.id == id).map(|c| vec![&c.root]).unwrap_or_default(),
            Owner::Block => vec![],
        };
        let mut out = vec![];
        for root in roots { root.walk(&mut |n| if kinds.contains(&n.kind) { out.push(n.id) }); }
        out
    }

    /// A search, then its results kept in the state of its page or component (`field`), which what shows them reads,
    /// as FlutterFlow keeps them in the page's model.
    fn keep_results(&self, mut c: ActionCall, body: &Value, owner: Owner, field: &str) -> Vec<Action> {
        if flag(body, "disableAction") == Some(true) { c.disabled = true; }
        let kind = match owner { Owner::Page(_) => "update_page_state", Owner::Component(_) => "update_component_state", Owner::Block => return vec![Action::Do(c)] };
        let Some(mut keep) = crate::action::def(kind).map(crate::action::new_call) else { return vec![Action::Do(c)] };
        let mut b = Binding::new(Source::CustomExpression, crate::editor::data::variable_sources::DART);
        b.args.insert("expression".into(), Input::literal(VarType::String, crate::action::ident(&c.output)));
        b.ty = Some(VarType::Json);
        keep.params.insert("variable".into(), field.into());
        keep.params.insert("op".into(), StateOp::Set.label().into());
        keep.params.insert("value".into(), crate::core::bindings::bound_value(&b));
        keep.disabled = c.disabled;
        vec![Action::Do(c), Action::Do(keep)]
    }

    /// A Date/Time Picker or an Upload Media of a widget a Form's rule checks (FlutterFlow's `datePicker`, `uploadData`
    /// rules): it keeps its result for the rule (crate::editor::property::form_validation::KEEP).
    fn keep_for_rule(&self, c: &mut crate::core::model::ActionCall, check: &str) {
        let Some(w) = self.widget else { return };
        if crate::editor::property::form_validation::rule_of(self.project, w).is_some_and(|r| r.check == check) {
            c.params.insert(crate::editor::property::form_validation::KEEP.into(), w.to_string());
        }
    }

    /// One of the kinds of actions `action` leaves to this; None for a kind no FlutterFlow template has.
    pub(super) fn more(&mut self, kind: &str, v: &Value, body: &Value, owner: Owner, output: &str) -> Option<Result<Vec<Action>, String>> {
        let call = |id: &str| crate::action::def(id).map(crate::action::new_call).ok_or_else(|| format!("{id} isn't in the catalogue"));
        let mut c = match kind {
            // Execute Callback: the component's Action parameter, with the values given to its arguments.
            "executeCallbackAction" => {
                let mut c = match call("execute_callback") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let scope = self.owner_key(owner);
                let name = v.get("parameterIdentifier").and_then(|i| self.parameter(scope.as_deref(), i)).unwrap_or_default();
                c.params.insert("name".into(), name);
                for (key, arg) in v.pointer("/argumentValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                    let param = self.parameter_by_key(scope.as_deref(), &key).unwrap_or(key.clone());
                    let value = self.value(arg.get("value"), owner, None);
                    c.params.insert(format!("arg:{param}"), value);
                }
                c
            }
            // Validate Form: the form's check, and the flow stops when it fails (FlutterFlow's generated
            // `if (… !validate()) { return; }`).
            "validateFormAction" => {
                let Some(id) = self.widget_id(path_key(v.get("formNodeKeyPath"))) else { return Some(Err("its form isn't in the imported tree".into())) };
                let mut c = match call("validate_form") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                self.forms += 1;
                c.output = if output.is_empty() { format!("formValid{}", if self.forms > 1 { self.forms.to_string() } else { String::new() }) } else { output.to_string() };
                let stop = Action::Conditional { condition: Condition { left: ident(&c.output), op: CondOp::IsTrue, ..Default::default() }, then: vec![], else_ifs: vec![], otherwise: vec![Action::Terminate] };
                if flag(body, "disableAction") == Some(true) { c.disabled = true; return Some(Ok(vec![Action::Do(c)])); }
                return Some(Ok(vec![Action::Do(c), stop]));
            }
            // Timer: Start, Pause, Reset, Stop on the page's timer (the action names none: a page has one).
            "timer" => {
                let mut c = match call("timer") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let named = self.widget_id(path_key(v.get("timerNodeKeyRef")).or_else(|| path_key(v.get("timerNodeKeyPath"))));
                let timers = self.owner_widgets(owner, &[Kind::Timer]);
                let Some(id) = named.or_else(|| timers.first().copied()) else { return Some(Err("its timer isn't in the imported tree".into())) };
                if named.is_none() && timers.len() > 1 { self.note(format!("a timer action names no timer: the first of the {} timers is used", timers.len())); }
                c.params.insert("widget".into(), id.to_string());
                let action = match text_of(v, "type").as_deref() { Some("PAUSE_TIMER") => "Pause", Some("RESET_TIMER") => "Reset", Some("STOP_TIMER") => "Stop", _ => "Start" };
                c.params.insert("action".into(), action.into());
                c
            }
            // Widget Animation, Lottie and Rive.
            "animation" => {
                let (id, a) = if let Some(w) = v.get("widgetAnimation") {
                    let mut c = match call("widget_animation") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                    let action = match text_of(w, "actionType").as_deref() { Some("RESET_ANIMATION") => "Reset", Some("REVERSE_ANIMATION") => "Reverse", Some("STOP_ANIMATION") => "Stop", _ => "Start" };
                    c.params.insert("action".into(), action.into());
                    (self.widget_id(path_key(w.get("animationNodeKeyRef"))), c)
                } else if let Some(r) = v.get("riveAnimation") {
                    let mut c = match call("rive_animation") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                    c.params.insert("action".into(), if flag(r, "startStop") == Some(false) { "Pause" } else { "Play" }.into());
                    (self.widget_id(path_key(r.get("animationNodeKeyRef"))), c)
                } else if let Some(l) = v.get("lottieAnimation") {
                    let mut c = match call("lottie_animation") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                    let action = match text_of(l, "actionType").or_else(|| text_of(l, "type")).as_deref() { Some(t) if t.contains("PAUSE") => "Pause", Some(t) if t.contains("STOP") => "Stop", _ => "Play" };
                    c.params.insert("action".into(), action.into());
                    (self.widget_id(path_key(l.get("animationNodeKeyRef"))), c)
                } else {
                    return Some(Err("an animation of another kind".into()));
                };
                // A disabled action on a widget deleted since: kept, disabled, as FlutterFlow keeps it (its code leaves it out).
                let id = match id { Some(id) => id.to_string(), None if flag(body, "disableAction") == Some(true) => { self.note("a disabled animation of a widget deleted since: kept, disabled".into()); String::new() } None => return Some(Err("its animated widget isn't in the imported tree".into())) };
                let mut c = a;
                c.params.insert("widget".into(), id);
                c
            }
            "setFormField" => {
                let info = v.get("formFieldInfo").cloned().unwrap_or(Value::Null);
                let key = path_key(info.get("nodeKeyPath")).or_else(|| path_key(info.get("nodeKeyRef"))).or_else(|| path_key(info.get("legacyNodeKeyRef"))).or_else(|| text_of(&info, "legacyNodeKey"));
                let Some(id) = self.widget_id(key) else { return Some(Err("its form field isn't in the imported tree".into())) };
                let mut c = match call("set_form_field") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                let value = self.value(info.get("value"), owner, None);
                c.params.insert("value".into(), value);
                c
            }
            // Clear Text Fields: one per field it names (the catalogue's clears one, or all of the page's).
            "clearTextFieldAction" => {
                let paths = v.get("nodeKeyPaths").and_then(Value::as_array).cloned().unwrap_or_default();
                let ids: Vec<u64> = paths.iter().filter_map(|p| self.widget_id(path_key(Some(p)))).collect();
                if ids.is_empty() && !paths.is_empty() { return Some(Err("its text fields aren't in the imported tree".into())) }
                let disabled = flag(body, "disableAction") == Some(true);
                let mut out = vec![];
                for id in ids {
                    let mut c = match call("clear_text_fields") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                    c.params.insert("widget".into(), id.to_string());
                    c.disabled = disabled;
                    out.push(Action::Do(c));
                }
                if out.is_empty() { let mut c = match call("clear_text_fields") { Ok(c) => c, Err(e) => return Some(Err(e)) }; c.disabled = disabled; out.push(Action::Do(c)); }
                return Some(Ok(out));
            }
            // Reset Form Fields: the catalogue's resets the page's fields, which holds the ones FlutterFlow names.
            "resetFormField" => match call("reset_form_fields") { Ok(c) => c, Err(e) => return Some(Err(e)) },
            "scrollToPercentage" => {
                let Some(id) = self.widget_id(path_key(v.get("scrollableNodeKeyRef"))) else { return Some(Err("its scrollable isn't in the imported tree".into())) };
                let mut c = match call("scroll_to") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                c.params.insert("mode".into(), "Percentage".into());
                c.params.insert("value".into(), text_of(v, "percentage").unwrap_or_else(|| "0".into()));
                c.params.insert("duration".into(), text_of(v, "durationMillis").unwrap_or_else(|| "100".into()));
                c
            }
            "uploadData" => {
                let mut c = match call("upload_save_media") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let s = v.get("settings").cloned().unwrap_or(Value::Null);
                let source = match text_of(&s, "source").as_deref() { Some("CAMERA") => "Camera", Some("GALLERY") => "Gallery", _ => "Camera or Gallery" };
                c.params.insert("source".into(), source.into());
                let (photo, video) = (flag(&s, "allowedTypes.photo") != Some(false), flag(&s, "allowedTypes.video") == Some(true));
                c.params.insert("media".into(), match (photo, video) { (true, true) => "Image or Video", (false, true) => "Video", _ => "Image" }.into());
                if let Some(w) = text_of(&s, "maxResolution.width") { c.params.insert("max_width".into(), w); }
                c.output = output.to_string();
                self.keep_for_rule(&mut c, crate::editor::property::form_validation::UPLOAD);
                c
            }
            "clearUploadedData" => match call("clear_uploaded_data") { Ok(c) => c, Err(e) => return Some(Err(e)) },
            "hapticFeedback" => {
                let mut c = match call("haptic_feedback") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let t = match text_of(v, "type").as_deref() { Some(t) if t.ends_with("MEDIUM") => "Medium", Some(t) if t.ends_with("HEAVY") => "Heavy", Some(t) if t.ends_with("SELECTION") || t.ends_with("SELECTION_CLICK") => "Selection Click", Some(t) if t.ends_with("VIBRATE") => "Vibrate", _ => "Light" };
                c.params.insert("type".into(), t.into());
                c
            }
            "hideSnackBar" => match call("hide_snack_bar") { Ok(c) => c, Err(e) => return Some(Err(e)) },
            "drawer" => match text_of(v, "type").as_deref() {
                Some("CLOSE_DRAWER") => match call("close_drawer") { Ok(c) => c, Err(e) => return Some(Err(e)) },
                other => {
                    let mut c = match call("open_drawer") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                    c.params.insert("drawer".into(), if other == Some("OPEN_END_DRAWER") { "End Drawer" } else { "Drawer" }.into());
                    c
                }
            },
            "sendEmail" => {
                let mut c = match call("send_email") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                for (key, field) in [("to", "emailAddress"), ("subject", "subject"), ("body", "body")] {
                    let value = self.text(v.get(field), owner);
                    c.params.insert(key.into(), value);
                }
                c
            }
            "callNumber" => {
                let mut c = match call("call_number") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let value = self.text(v.get("phoneNumber"), owner);
                c.params.insert("number".into(), value);
                c
            }
            "sendSms" | "sendSMS" => {
                let mut c = match call("send_sms") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let (number, message) = (self.text(v.get("phoneNumber"), owner), self.text(v.get("message").or_else(|| v.get("body")), owner));
                c.params.insert("number".into(), number);
                c.params.insert("message".into(), message);
                c
            }
            "datePicker" => {
                let mut c = match call("date_time_picker") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let mode = match text_of(v, "pickerType").as_deref() { Some(t) if t.ends_with("_TIME") => "Time", Some(t) if t.ends_with("DATE_TIME") || t.ends_with("DATETIME") => "Date and Time", _ => "Date" };
                c.params.insert("mode".into(), mode.into());
                c.output = if output.is_empty() { "datePicked".into() } else { output.to_string() };
                self.keep_for_rule(&mut c, crate::editor::property::form_validation::DATE);
                c
            }
            // Expand Image: the image of the widget it is on (FlutterFlow's names none: the tapped one).
            "expandImage" => {
                let mut c = match call("expand_image") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let image = v.get("imagePath").or_else(|| v.get("image")).map(|x| self.value(Some(x), owner, Some(VarType::ImagePath)))
                    .or_else(|| self.widget.and_then(|id| crate::studio::find_node(self.project, id)).and_then(|n| {
                        // The widget's own picture, else the first one it holds (an image in a container).
                        let mut found = None;
                        n.walk(&mut |x| if found.is_none() && (x.props.bindings.contains_key("image_path") || !x.props.image_path().trim().is_empty()) && matches!(x.kind, Kind::Image | Kind::CircleImage) {
                            found = Some(match x.props.bindings.get("image_path") { Some(b) => bound_value(b), None => x.props.image_path().clone() });
                        });
                        found
                    }))
                    .unwrap_or_default();
                // Else the picture its file names (an asset or a URL, as the archive keeps it).
                let image = if !image.trim().is_empty() { image } else {
                    self.widget_file.as_ref().and_then(|f| yaml(self.files, f)).and_then(|w| text_of(&w, "props.image.pathValue.inputValue").or_else(|| text_of(&w, "props.image.legacyPath"))).unwrap_or_default()
                };
                // Else its picture set from a variable the tree's reader left unbound (a component's parameter, a
                // list's item, a state variable with operations): that value, as FlutterFlow's code passes it.
                let image = if !image.trim().is_empty() { image } else {
                    let path = self.widget_file.as_ref().and_then(|f| yaml(self.files, f)).and_then(|w| at(&w, "props.image.pathValue").filter(|p| p.get("variable").is_some()).cloned());
                    let value = path.as_ref().map(|p| self.value(Some(p), owner, Some(VarType::ImagePath))).unwrap_or_default();
                    // A variable this build can't name (the item of a list it doesn't generate): the picture the
                    // builder shows, as the widget itself does.
                    if !value.is_empty() { value } else {
                        path.as_ref().and_then(|p| text_of(p, "mostRecentInputValue").or_else(|| text_of(p, "variable.uiBuilderValue.serializedValue"))).unwrap_or_default()
                    }
                };
                if image.trim().is_empty() { self.note("Expand Image on a widget without an image".into()); }
                c.params.insert("image".into(), image);
                c
            }
            "copyToClipboard" => {
                let mut c = match call("copy_to_clipboard") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let text = self.text(v.get("textToCopy"), owner);
                c.params.insert("text".into(), text);
                c
            }
            "share" => {
                let mut c = match call("share") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let text = self.text(v.get("shareLink").or_else(|| v.get("text")), owner);
                c.params.insert("text".into(), text);
                c
            }
            "requestPermissions" => {
                let mut c = match call("request_permissions") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("permission".into(), permission(&text_of(v, "permissionType").unwrap_or_default()).into());
                c
            }
            "clearQueryCache" => {
                let mut c = match call("clear_query_cache") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let key = text_of(v, "cacheManagerIdentifier.key").unwrap_or_default();
                let name = self.query_caches.get(&key).cloned().or_else(|| text_of(v, "cacheManagerIdentifier.name")).unwrap_or(key);
                c.params.insert("query".into(), name);
                if v.get("uniqueQueryKey").is_some_and(|k| k.as_object().is_some_and(|o| !o.is_empty())) {
                    let key = self.value(v.get("uniqueQueryKey"), owner, Some(VarType::String));
                    c.params.insert("key".into(), key);
                }
                c
            }
            "startPeriodic" => {
                let mut c = match call("start_periodic_action") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("name".into(), text_of(v, "periodicTimerName").unwrap_or_else(|| "periodicAction".into()));
                c.params.insert("interval".into(), text_of(v, "durationMillis").unwrap_or_else(|| "1000".into()));
                c.params.insert("start_immediately".into(), (flag(v, "startImmediately") != Some(false)).to_string());
                // Its actions: an action block of its own, run at each tick.
                if let Some(chain) = v.get("actions").or_else(|| v.get("periodicAction")) {
                    let name = text_of(v, "periodicTimerName").unwrap_or_else(|| "periodicAction".into());
                    let block = self.callback_block("periodic", &name, chain, vec![], owner);
                    c.params.insert("block".into(), block);
                }
                c
            }
            "stopPeriodic" => {
                let mut c = match call("stop_periodic_action") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let key = text_of(v, "timerActionKeyRef.key").unwrap_or_default();
                let name = text_of(v, "periodicTimerName").or_else(|| self.periodic_names.get(&key).cloned()).unwrap_or_else(|| "periodicAction".into());
                c.params.insert("name".into(), name);
                c
            }
            "startAudioRecord" => match call("start_audio_recording") { Ok(c) => c, Err(e) => return Some(Err(e)) },
            "stopAudioRecord" => {
                let mut c = match call("stop_audio_recording") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.output = if output.is_empty() { "recordedAudio".into() } else { output.to_string() };
                c
            }
            "walkthrough" => {
                let mut c = match call("walkthrough") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let (action, w) = if let Some(w) = v.get("start") { ("Start", w) } else if let Some(w) = v.get("next") { ("Next", w) } else if let Some(w) = v.get("skip") { ("Skip", w) } else { ("Start", v) };
                c.params.insert("action".into(), action.into());
                let key = text_of(w, "walkthroughIdentifier.key").unwrap_or_default();
                let tour = self.walkthroughs.get(&key).cloned().or_else(|| text_of(w, "walkthroughIdentifier.name")).unwrap_or_default();
                c.params.insert("tour".into(), tour);
                c
            }
            "deleteData" => {
                let mut c = match call("delete_data") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("destination".into(), if text_of(v, "destination").is_some_and(|d| d.contains("SUPABASE")) { "Supabase Storage" } else { "Firebase Storage" }.into());
                let url = self.value(v.get("url"), owner, Some(VarType::String));
                c.params.insert("url".into(), url);
                c
            }
            "colorPicker" => {
                let mut c = match call("color_picker") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                if let Some(x) = v.get("initiallySelectedColor") { let initial = self.value(Some(x), owner, Some(VarType::Color)); c.params.insert("initial".into(), initial); }
                c.output = if output.is_empty() { "colorPicked".into() } else { output.to_string() };
                c
            }
            "swipeableStack" => {
                let Some(id) = self.widget_id(path_key(v.get("swipeableStackNodeKeyRef"))) else { return Some(Err("its swipeable stack isn't in the imported tree".into())) };
                let mut c = match call("swipeable_stack") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                let action = match text_of(v, "swipeType").as_deref() { Some("RIGHT") => "Swipe Right", Some("TOP") | Some("UP") => "Swipe Up", Some("BOTTOM") | Some("DOWN") => "Swipe Down", Some("UNDO") => "Undo", _ => "Swipe Left" };
                c.params.insert("action".into(), action.into());
                c
            }
            "barcodeScanner" => {
                let mut c = match call("scan_barcode") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let cancel = self.text(v.get("cancelButtonText"), owner);
                c.params.insert("cancel".into(), if cancel.is_empty() { "Cancel".into() } else { cancel });
                c.params.insert("mode".into(), if flag(v, "barcodeMode") == Some(true) { "Barcode" } else { "QR" }.into());
                c.output = if output.is_empty() { "scannedCode".into() } else { output.to_string() };
                c
            }
            "mapLauncherAction" => {
                let mut c = match call("map_launcher") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let title = self.text(v.get("title"), owner);
                c.params.insert("title".into(), title);
                if let Some(x) = v.get("location") {
                    let location = self.value(Some(x), owner, Some(VarType::LatLng));
                    c.params.insert("latitude".into(), location.clone());
                    c.params.insert("longitude".into(), location);
                } else if let Some(x) = v.get("address") {
                    let address = self.value(Some(x), owner, Some(VarType::String));
                    c.params.insert("address".into(), address);
                }
                c
            }
            "clearSignature" => {
                let ids: Vec<u64> = v.get("signatureNodeKeyRefs").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|r| self.widget_id(path_key(Some(r)))).collect();
                let Some(id) = ids.first() else { return Some(Err("its signature isn't in the imported tree".into())) };
                let mut c = match call("clear_signatures") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                c
            }
            "uploadSignature" => {
                let Some(id) = self.widget_id(path_key(v.get("signatureNodeKeyRef"))) else { return Some(Err("its signature isn't in the imported tree".into())) };
                let mut c = match call("upload_signature") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("widget".into(), id.to_string());
                c.output = if output.is_empty() { "uploadedSignatureUrl".into() } else { output.to_string() };
                c
            }
            "algoliaSearch" => {
                let a = v.get("algolia").unwrap_or(v);
                let mut c = match call("algolia_search") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("index".into(), text_of(a, "collectionIdentifier.name").unwrap_or_default());
                let term = self.value(a.get("searchTerm"), owner, Some(VarType::String));
                c.params.insert("term".into(), term);
                if let Some(n) = text_of(a, "maxResults").or_else(|| text_of(a, "maxResultsValue.inputValue")) { c.params.insert("max".into(), n); }
                c.output = if output.is_empty() { super::ALGOLIA_RESULTS.1.into() } else { output.to_string() };
                return Some(Ok(self.keep_results(c, body, owner, super::ALGOLIA_RESULTS.0)));
            }
            "simpleSearchAction" => {
                let mut c = match call("simple_search") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                // The list searched: strings, documents (a query's), or a whole collection, with the fields it
                // searches in the documents.
                let list = v.get("strings").or_else(|| v.pointer("/documents/variable").map(|_| &v["documents"])).map(|x| self.value(Some(x), owner, None)).unwrap_or_default();
                c.params.insert("list".into(), list);
                if let Some(collection) = text_of(v, "collection.collectionIdentifier.name") { c.params.insert("collection".into(), collection); }
                let fields: Vec<String> = v.pointer("/collection/searchableFields").or_else(|| v.pointer("/documents/searchableFields"))
                    .and_then(Value::as_array).map(|a| a.iter().filter_map(|f| f.as_str().map(str::to_string)).collect()).unwrap_or_default();
                if !fields.is_empty() { c.params.insert("fields".into(), fields.join(",")); }
                let term = self.value(v.get("searchTerm"), owner, Some(VarType::String));
                c.params.insert("term".into(), term);
                c.output = if output.is_empty() { super::SEARCH_RESULTS.1.into() } else { output.to_string() };
                return Some(Ok(self.keep_results(c, body, owner, super::SEARCH_RESULTS.0)));
            }
            "triggerPushNotification" => {
                let mut c = match call("trigger_push_notification") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                for (key, field) in [("title", "notificationTitle"), ("message", "notificationText")] {
                    let value = self.text(v.get(field), owner);
                    c.params.insert(key.into(), value);
                }
                if let Some(page) = text_of(v, "initialPageNodeKeyRef.key").and_then(|k| self.keys.pages.get(&k)) { c.params.insert("page".into(), page.to_string()); }
                c
            }
            "generateCurrentPageLink" => {
                let mut c = match call("generate_current_page_link") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("short".into(), (flag(v, "isShortLink") == Some(true)).to_string());
                for (key, field) in [("title", "title"), ("description", "description"), ("image", "previewImageUrl")] {
                    let value = self.text(v.get(field), owner);
                    c.params.insert(key.into(), value);
                }
                c.output = if output.is_empty() { "currentPageLink".into() } else { output.to_string() };
                c
            }
            "supabaseEdgeFunctionCall" => {
                let mut c = match call("supabase_edge_function_call") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("name".into(), text_of(v, "edgeFunctionIdentifier.name").unwrap_or_default());
                let scope = text_of(v, "edgeFunctionIdentifier.key");
                for (key, arg) in v.pointer("/parameterValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                    let param = self.parameter_by_key(scope.as_deref(), &key).unwrap_or(key.clone());
                    let value = self.value(arg.get("value"), owner, None);
                    c.params.insert(format!("arg:{param}"), value);
                }
                c.output = if output.is_empty() { "edgeFunction".into() } else { output.to_string() };
                c
            }
            "gemini" => {
                let mut c = match call("gemini") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let g = v.get("generateText").or_else(|| v.get("textFromImage")).unwrap_or(v);
                let prompt = self.text(g.get("prompt"), owner);
                c.params.insert("prompt".into(), prompt);
                c.output = if output.is_empty() { "geminiResponse".into() } else { output.to_string() };
                c
            }
            "aiAgent" => {
                let mut c = match call("ai_agent") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                let m = v.get("sendMessage").unwrap_or(v);
                // The agent by its key (`agentId`, the agents of ai-agents.yaml), else by the name the action kept.
                let by_key = text_of(m, "agentId.key").and_then(|k| {
                    let agents = yaml(self.files, "ai-agents.yaml")?.get("agents")?.as_array()?.clone();
                    agents.iter().find(|a| text_of(a, "identifier.key").as_deref() == Some(k.as_str())).and_then(|a| text_of(a, "identifier.name"))
                });
                c.params.insert("agent".into(), by_key.or_else(|| text_of(m, "agentIdentifier.name")).or_else(|| text_of(m, "conversationId")).unwrap_or_default());
                let message = self.text(m.get("textInput"), owner);
                c.params.insert("message".into(), message);
                c.output = if output.is_empty() { "agentResponse".into() } else { output.to_string() };
                c
            }
            "revenueCat" => {
                let mut c = match call("revenuecat") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                if let Some(p) = v.get("purchase") {
                    c.params.insert("action".into(), "Purchase".into());
                    let package = self.value(p.get("packageId"), owner, Some(VarType::String));
                    c.params.insert("package".into(), package);
                } else if v.get("restore").is_some() {
                    c.params.insert("action".into(), "Restore Purchases".into());
                } else {
                    c.params.insert("action".into(), "Get Offerings".into());
                }
                c.output = if output.is_empty() { "didPurchase".into() } else { output.to_string() };
                c
            }
            // A method of a custom class's instance (Custom Class Actions › Call Method).
            "customInterfaceMethodCall" => {
                let mut c = match call("class_call_method") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("class".into(), text_of(v, "interfaceIdentifier.name").or_else(|| self.instance_class(v.get("interfaceInstance"))).unwrap_or_default());
                c.params.insert("member".into(), text_of(v, "methodIdentifier.name").unwrap_or_default());
                if let Some(instance) = v.get("interfaceInstance") { let x = self.value(Some(&serde_json::json!({ "variable": instance })), owner, None); c.params.insert("instance".into(), x); }
                for (key, arg) in v.pointer("/parameterValues/arguments").and_then(Value::as_object).cloned().unwrap_or_default() {
                    let value = self.value(arg.get("value"), owner, None);
                    c.params.insert(format!("arg:{key}"), value);
                }
                c.output = output.to_string();
                c
            }
            // Dart written in the flow (FlutterFlow's Custom Code action).
            "customCodeCall" => {
                let mut c = match call("custom_code_call") { Ok(c) => c, Err(e) => return Some(Err(e)) };
                c.params.insert("code".into(), text_of(v, "code").unwrap_or_default());
                c
            }
            _ => return None,
        };
        if flag(body, "disableAction") == Some(true) { c.disabled = true; }
        Some(Ok(vec![Action::Do(c)]))
    }
}
