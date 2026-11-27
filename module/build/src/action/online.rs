//! The actions that call the project's own online services from the exported app (RESTE_A_FAIRE.md § 1, « Impossible
//! hors ligne »: the editor can't call them, the exported app does): Custom
//! Cloud Function Call, Supabase Edge Function Call and Supabase Rpc Call, Delete Data, the upload of Upload Signature,
//! streaming API responses (the API Call's "Streaming Response Actions") and Cancel Streaming Response Subscription,
//! Generate Current Page Link and Group Chat Action.
//!
//! The editor can't reach these services offline (its preview simulates them), but the exported app calls the
//! project's Firebase or Supabase as FlutterFlow's code does. Their Dart is the original's generators', read in its
//! object pool, where each generator's pieces follow one another in the order it loads them
//! (evidence/page-overview-deep20261111/snapshot/text/pp.txt; MECHANICS.md, "Actions calling online services"). A
//! project without the service an action needs gets a validation error, as the original gives one.

pub use fullapp_build_core::action::online::*;
use crate::export::codegen::{camel, dart_str, pascal, CodeFile};
use crate::editor::code::custom::Parameter;
use crate::core::model::*;
use crate::editor::data::sources::SourceFile;
use crate::core::project_setting as setting;
use serde_json::Value;

// ---------------------------------------------------------------- the editor

/// A value row: the field and its {x} menu of variables (as custom code arguments are given).
fn value_row(ui: &mut egui::Ui, label: &str, help: &str, value: &mut String, vars: &[String]) -> bool {
    use egui::RichText;
    let mut changed = false;
    let r = ui.label(RichText::new(label).color(crate::studio::MUTED).size(12.5));
    if !help.is_empty() {
        r.on_hover_text(help);
    }
    ui.horizontal(|ui| {
        changed |= ui.add(egui::TextEdit::singleline(value).desired_width((ui.available_width() - 48.0).max(80.0))).changed();
        ui.menu_button("{x}", |ui| {
            for var in vars {
                if ui.button(var).clicked() {
                    *value = format!("{{{{{var}}}}}");
                    changed = true;
                    ui.close();
                }
            }
        });
    });
    changed
}

/// A choice among names (a function, a call, an action block); `none` is the empty choice's label.
fn name_choice(ui: &mut egui::Ui, id: &str, label: &str, value: &mut String, names: &[String], none: &str) -> bool {
    use egui::RichText;
    ui.label(RichText::new(label).color(crate::studio::MUTED).size(12.5));
    let before = value.clone();
    let shown = if value.is_empty() { none.to_string() } else if names.contains(value) { value.clone() } else { format!("{value} (not found)") };
    egui::ComboBox::from_id_salt(id).selected_text(shown).width(260.0).show_ui(ui, |ui| {
        ui.selectable_value(value, String::new(), none);
        for n in names {
            ui.selectable_value(value, n.clone(), n);
        }
    });
    *value != before
}

/// The rows of an argument group ("Set Cloud Function Parameters"…): one per parameter, its value as `arg:<name>`.
fn argument_rows(ui: &mut egui::Ui, title: &str, help: &str, c: &mut ActionCall, params: &[Parameter], vars: &[String]) -> bool {
    use egui::RichText;
    let mut changed = false;
    ui.add_space(6.0);
    ui.label(RichText::new(title).strong()).on_hover_text(help);
    if params.is_empty() {
        ui.label(RichText::new("No parameters.").color(crate::studio::MUTED).size(11.5));
    }
    for param in params {
        let key = format!("arg:{}", param.name);
        let mut v = c.get(&key).to_string();
        let label = format!("{} · {}{}", param.name, crate::editor::code::custom::ty(&param.ty, param.is_list, param.nullable), if param.nullable { "" } else { " (required)" });
        if value_row(ui, &label, "", &mut v, vars) {
            c.params.insert(key, v);
            changed = true;
        }
    }
    changed
}

/// The settings of an action of this module, as the original's panels show them (and the API Call's when it calls a
/// defined API call). Returns None when the action's rows are the catalogue's (drawn by the caller), else whether a
/// setting changed. `vars`: the variables a value can use; `blocks`: the action blocks.
pub fn editor_ui(ui: &mut egui::Ui, c: &mut ActionCall, p: &Project, vars: &[String]) -> Option<bool> {
    use egui::RichText;
    let muted = crate::studio::MUTED;
    let mut changed = false;
    let blocks: Vec<String> = p.action_blocks.iter().map(|b| b.name.clone()).collect();
    match c.kind.as_str() {
        "cloud_function_call" => {
            let names: Vec<String> = p.custom_code.iter().filter(|f| f.category == "Cloud Functions").map(|f| f.name.clone()).collect();
            let mut name = c.get("name").to_string();
            if name_choice(ui, "cloud_function_name", "Cloud Function Name", &mut name, &names, "Select a cloud function") {
                c.params.insert("name".into(), name);
                changed = true;
            }
            if names.is_empty() {
                ui.label(RichText::new("No cloud functions yet: create one in the Cloud Functions tab.").color(muted).size(11.5));
            }
            if let Some(f) = cloud_function(p, c.get("name")).cloned() {
                changed |= argument_rows(ui, "Set Cloud Function Parameters", "Pass in the arguments to your cloud function, either from a specific value or variable.", c, &f.parameters, vars);
                ui.label(RichText::new(format!("The output ({}) has succeeded, errorCode, resultAsString, jsonBody and data.", response_class(&f))).color(muted).size(11.5));
            }
        }
        "supabase_edge_function_call" => {
            let names: Vec<String> = p.custom_code.iter().filter(|f| f.category == EDGE).map(|f| f.name.clone()).collect();
            let mut name = c.get("name").to_string();
            if name_choice(ui, "edge_function_name", "Edge Function", &mut name, &names, "Select an edge function") {
                c.params.insert("name".into(), name);
                changed = true;
            }
            if names.is_empty() {
                ui.label(RichText::new("No edge functions yet: create one in the Cloud Functions tab (Supabase Edge Function).").color(muted).size(11.5));
            }
            if let Some(f) = edge_function(p, c.get("name")).cloned() {
                changed |= argument_rows(ui, "Set Edge Function Parameters", "Pass in the request body values for your Edge Function, either from a specific value or variable.", c, &f.parameters, vars);
            }
        }
        "supabase_rpc_call" => {
            let functions = rpc_functions(p);
            let names: Vec<String> = functions.iter().map(|f| f.name.clone()).collect();
            let mut name = c.get("function").to_string();
            if name_choice(ui, "rpc_function_name", "Postgres Function", &mut name, &names, "Select a function") {
                c.params.insert("function".into(), name);
                changed = true;
            }
            if names.is_empty() {
                ui.label(RichText::new("No functions found").color(muted).size(12.0));
                ui.label(RichText::new("Connect Supabase and run \"Get Schema\" in Settings -> Supabase to import the Postgres functions of your project.").color(muted).size(11.5));
            }
            if let Some(f) = functions.into_iter().find(|f| f.name == c.get("function")) {
                let params: Vec<Parameter> = f.args.into_iter().map(|(a, _)| a).collect();
                changed |= argument_rows(ui, "Set Function Arguments", "Pass in the arguments for your Postgres function, either from a specific value or variable. Arguments with a default value in Postgres may be left unset.", c, &params, vars);
            }
        }
        "api_call" => {
            // "Group or Call Name": a call of the API Calls tab, or the URL typed here.
            let names: Vec<String> = p.api_calls.iter().map(|x| x.name.clone()).collect();
            let mut name = c.get("call").to_string();
            if name_choice(ui, "api_call_name", "Group or Call Name", &mut name, &names, "URL typed here") {
                if name.is_empty() { c.params.remove("call"); } else { c.params.insert("call".into(), name); }
                changed = true;
            }
            let Some(call) = api_call(p, c.get("call")).cloned() else {
                if names.is_empty() {
                    ui.label(RichText::new("Click the 'API Calls' tab on the lefthand menu to define your API Calls.").color(muted).size(11.5));
                }
                return if changed { Some(true) } else { None };
            };
            let params: Vec<Parameter> = call.variables.iter().map(api_parameter).collect();
            changed |= argument_rows(ui, "Variables", "", c, &params, vars);
            if call.streaming {
                ui.add_space(6.0);
                ui.label(RichText::new("Streaming Response Actions").strong()).on_hover_text("The relevant callback functions for processing a streamed response. This is only used by streaming API endpoints using the Server Sent Event protocol.");
                for (key, label, help) in [
                    ("on_message", "On Message", "Action called when a new message is received from the server over the stream. The message will be available to this callback as the onMessageInput action parameter."),
                    ("on_error", "On Error", "Action called when the response stream encounters an error. The error will be available to this callback as the onErrorInput action parameter."),
                    ("on_close", "On Close", "Action called when server indicates that the stream has been closed and there will be no more messages sent for this connection."),
                ] {
                    let mut block = c.get(key).to_string();
                    if name_choice(ui, key, label, &mut block, &blocks, "No action") {
                        if block.is_empty() { c.params.remove(key); } else { c.params.insert(key.into(), block); }
                        changed = true;
                    }
                    ui.label(RichText::new(help).color(muted).size(11.0));
                }
                ui.label(RichText::new("The action block receives the message (or the error) as {{data}}: {{data.serverSentEvent.data}}, {{data.serverSentEvent.jsonData}}, {{data.message}}.").color(muted).size(11.0));
                let mut key = c.get("key").to_string();
                if value_row(ui, "Stream Subscription Key", "Set the key that can be used to cancel the subscription for this streaming response.", &mut key, vars) {
                    if key.is_empty() { c.params.remove("key"); } else { c.params.insert("key".into(), key); }
                    changed = true;
                }
            }
        }
        "generate_current_page_link" => {
            let mut short = c.get("short") == "true";
            ui.horizontal(|ui| {
                ui.label("Generate Short Link").on_hover_text("Turn off to generate an ordinary app deep link without link previews or store redirects. Short links require FlutterFlow Dynamic Links.");
                if crate::editor::property::toggle(ui, &mut short).changed() {
                    c.params.insert("short".into(), short.to_string());
                    changed = true;
                }
            });
            if short {
                ui.label(RichText::new("Firebase Dynamic Links has been retired. Turn off Generate Short Link for an ordinary app deep link, or configure FlutterFlow Dynamic Links in App Settings > Dynamic Links before this action can generate short links.").color(crate::studio::RED).size(11.5));
                ui.add_space(4.0);
                ui.label(RichText::new("Link Preview Properties").strong()).on_hover_text("Set the properties for the preview bubble that users will see when they are sent the link.");
                for (key, label) in [("title", "Title"), ("description", "Description"), ("image", "Preview Image")] {
                    let mut v = c.get(key).to_string();
                    if value_row(ui, label, "", &mut v, vars) { c.params.insert(key.into(), v); changed = true; }
                }
                ui.label(RichText::new("iOS Settings").strong());
                let mut skip = c.get("skip_preview") == "true";
                ui.horizontal(|ui| {
                    ui.label("Skip Preview Page").on_hover_text("Whether the link should skip the app preview page and instead send the user directly to the app or App Store.");
                    if crate::editor::property::toggle(ui, &mut skip).changed() { c.params.insert("skip_preview".into(), skip.to_string()); changed = true; }
                });
                ui.label(RichText::new("Campaign (optional)").strong()).on_hover_text("Tells campaigns apart in Analytics. Arrives as utm_* on your web app, and as campaign data in your app.");
                for (key, label) in CAMPAIGN {
                    let mut v = c.get(key).to_string();
                    if value_row(ui, label, "", &mut v, vars) { c.params.insert((*key).into(), v); changed = true; }
                }
            } else {
                let base = link_base(p);
                ui.label(RichText::new(match &base {
                    Some(b) => format!("Firebase Dynamic Links has been retired. This action returns an ordinary app deep link without link previews or store redirects ({b}/…). Configure FlutterFlow Dynamic Links in App Settings > Dynamic Links for those features."),
                    None => "Turn on Enable Deep Linking in App Details › Routing & Deep Linking and set its URL Scheme and Host / Domain: the link is the app's deep link to the page.".into(),
                }).color(if base.is_some() { muted } else { crate::studio::RED }).size(11.5));
            }
        }
        "group_chat" => {
            let mut ty = if c.get("type").is_empty() { CHAT_TYPES[0].to_string() } else { c.get("type").to_string() };
            ui.label(RichText::new("Chat Action Type").color(muted).size(12.5)).on_hover_text("Whether to create a group chat or add/remove members. Note: You cannot add members to a 1:1 chat (must be a group).");
            let before = ty.clone();
            egui::ComboBox::from_id_salt("chat_action_type").selected_text(&ty).width(260.0).show_ui(ui, |ui| {
                for t in CHAT_TYPES { ui.selectable_value(&mut ty, t.to_string(), *t); }
            });
            if ty != before { c.params.insert("type".into(), ty.clone()); changed = true; }
            if ty != CHAT_TYPES[0] {
                let mut chat = c.get("chat").to_string();
                if value_row(ui, "Chat Document Variable", "Select the chat document to add/remove users.", &mut chat, vars) { c.params.insert("chat".into(), chat); changed = true; }
            }
            let mut mode = if c.get("users_mode").is_empty() { "Multiple Users".to_string() } else { c.get("users_mode").to_string() };
            ui.label(RichText::new("Single or Multiple Users").color(muted).size(12.5));
            let before = mode.clone();
            egui::ComboBox::from_id_salt("chat_users_mode").selected_text(&mode).width(260.0).show_ui(ui, |ui| {
                for t in ["Multiple Users", "Single User"] { ui.selectable_value(&mut mode, t.to_string(), t); }
            });
            if mode != before { c.params.insert("users_mode".into(), mode); changed = true; }
            let mut users = c.get("users").to_string();
            if value_row(ui, "Select User", "The users' document references (a list, or one user).", &mut users, vars) { c.params.insert("users".into(), users); changed = true; }
        }
        _ => return None,
    }
    Some(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(c: &Action, p: &Project) -> String {
        let Action::Do(c) = c else { panic!() };
        crate::action::dart_lines(c, &crate::export::codegen::Gen::new(p)).join("\n")
    }

    fn actions_of(p: &Project, button: u64) -> Vec<Action> {
        crate::studio::find_node(p, button).unwrap().flows[0].actions.clone()
    }

    fn problems_of(p: &Project) -> Vec<String> {
        crate::studio::FlowApp::project_issues(p).into_iter().map(|i| i.1).collect()
    }

    /// The golden project is the sample (written by `write_sample`): the T5 gate exports it.
    #[test]
    fn the_golden_project_is_the_sample_and_has_no_problem() {
        let path = crate::repo::root().join("golden/project/online_actions.json");
        let golden: Project = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let sample = sample_project();
        assert_eq!(golden.custom_code, sample.custom_code);
        assert_eq!(golden.settings, sample.settings);
        assert_eq!(golden.pages[0].root.children.iter().map(|n| n.flows.clone()).collect::<Vec<_>>(), sample.pages[0].root.children.iter().map(|n| n.flows.clone()).collect::<Vec<_>>());
        // What needs the person's Firebase account (its configuration files, the payments' deployed functions, the
        // Firestore rules) or their Google Maps API keys is left,
        // and the settings pages' own Issues (OneSignal's Firebase Authentication…) are the integrations' tests'.
        let pages: Vec<String> = crate::setting::integration::issues(&golden).into_iter().map(|(_, m)| m).collect();
        let problems: Vec<String> = problems_of(&golden).into_iter().filter(|m| !m.contains("Firebase Project ID") && !m.contains("Firebase config files are not uploaded") && !m.contains("Firebase functions not deployed") && !m.contains("Firestore rules not deployed") && !m.contains("requires a Google Maps API key") && !pages.contains(m)).collect();
        assert!(problems.is_empty(), "{problems:?}");
    }

    /// Writes golden/project/online_actions.json from the sample: `cargo test write_sample -- --ignored`.
    #[test]
    #[ignore = "writes golden/project/online_actions.json"]
    fn write_sample() {
        let path = crate::repo::root().join("golden/project/online_actions.json");
        std::fs::write(path, serde_json::to_string_pretty(&sample_project()).unwrap()).unwrap();
    }

    #[test]
    fn a_cloud_function_call_is_the_originals_callable_with_its_typed_response() {
        let p = sample_project();
        let code = lines(&actions_of(&p, 9301)[0], &p);
        assert_eq!(code, "AddNumbersCloudFunctionCallResponse sum;\ntry {\n  final result = await FirebaseFunctions.instance.httpsCallable('addNumbers').call({\n    'a': 1,\n    'b': 2,\n  });\n  sum = AddNumbersCloudFunctionCallResponse(\n    data: result.data,\n    succeeded: true,\n    resultAsString: result.data.toString(),\n    jsonBody: result.data,\n  );\n} on FirebaseFunctionsException catch (error) {\n  sum = AddNumbersCloudFunctionCallResponse(\n    errorCode: error.code,\n    succeeded: false,\n  );\n}");
        let files = crate::export::codegen::all_files(&p);
        let manager = files.iter().find(|f| f.path == "lib/backend/custom_cloud_functions/custom_cloud_function_response_manager.dart").unwrap();
        assert!(manager.text.contains("class AddNumbersCloudFunctionCallResponse {") && manager.text.contains("  int? data;\n"));
        let widgets = files.iter().find(|f| f.path == "lib/core/widgets.dart").unwrap();
        assert!(widgets.text.contains("export 'package:cloud_functions/cloud_functions.dart' show FirebaseFunctions, FirebaseFunctionsException;"));
        assert!(crate::setting::project_setup::dependency::model::detected_dependencies(&p).iter().any(|d| d.name == "cloud_functions"));
        // Another region than us-central1: instanceFor.
        let mut q = p.clone();
        setting::firebase::REGION.set(&mut q, "europe-west1");
        assert!(lines(&actions_of(&q, 9301)[0], &q).contains("FirebaseFunctions.instanceFor(region: 'europe-west1').httpsCallable('addNumbers')"));
    }

    #[test]
    fn supabase_edge_function_and_rpc_calls_are_the_originals() {
        let p = sample_project();
        let actions = actions_of(&p, 9301);
        assert_eq!(lines(&actions[2], &p), "final greetingResponse = await Supabase.instance.client.functions.invoke(\n  'greet',\n  body: {\n    'name': 'Ada',\n  },\n);\nfinal greeting = greetingResponse.data as String?;");
        assert_eq!(lines(&actions[3], &p), "final rpcResult = await SupaFlow.client.rpc(\n  'add_numbers',\n  params: {\n    'a': 3,\n  },\n);");
        // Without an output name the response is named after the function (in camelCase), else "edgeFunctionResponse".
        let Action::Do(mut edge) = actions[2].clone() else { panic!() };
        edge.output.clear();
        assert!(crate::action::dart_lines(&edge, &crate::export::codegen::Gen::new(&p)).join("\n").starts_with("final greetResponse = await Supabase.instance.client.functions.invoke("));
        let mut q = p.clone();
        for f in q.custom_code.iter_mut().filter(|f| f.name == "greet") { f.name = "--".into(); }
        edge.params.insert("name".into(), "--".into());
        assert!(crate::action::dart_lines(&edge, &crate::export::codegen::Gen::new(&q)).join("\n").starts_with("final edgeFunctionResponse = await Supabase.instance.client.functions.invoke("));
        assert_eq!(rpc_functions(&p), vec![RpcFunction { name: "add_numbers".into(), args: vec![
            (Parameter { name: "a".into(), ty: "int".into(), is_list: false, nullable: false }, false),
            (Parameter { name: "b".into(), ty: "int".into(), is_list: false, nullable: true }, true),
        ] }]);
        let files = crate::export::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == "supabase/functions/greet/index.ts" && f.text.contains("const { name } = await req.json()")));
        assert!(files.iter().any(|f| f.path == "supabase/config.toml" && f.text.contains("[functions.greet]\nverify_jwt = true")));
    }

    #[test]
    fn a_new_call_is_named_as_the_originals_add_action_closure_names_it() {
        let shape = |name: &str, base: &str| name.len() == base.len() + 3 && name.starts_with(base) && name[base.len()..].chars().all(|c| crate::action::RANDOM_CHARS.contains(c));
        let picked = |kind: &str, params: &[(&str, &str)]| {
            let mut c = crate::action::new_call(crate::action::def(kind).unwrap());
            for (k, v) in params { c.params.insert((*k).into(), (*v).into()); }
            crate::action::added(Action::Do(c))
        };
        let output = |a: &Action| match a { Action::Do(c) => c.output.clone(), _ => panic!("{a:?}") };
        for (kind, base) in [("cloud_function_call", "cloudFunction"), ("supabase_edge_function_call", "edgeFunction"), ("api_call", "apiResult"), ("supabase_rpc_call", "rpcResult")] {
            let new = picked(kind, &[("name", "greet")]);
            assert!(shape(&output(&new[0]), base), "{kind}: {}", output(&new[0]));
            // After a Cloud Function or API call, a Conditional on its `succeeded`, both branches empty.
            if matches!(kind, "cloud_function_call" | "api_call") {
                assert_eq!(new.len(), 2);
                let Action::Conditional { condition, then, else_ifs, otherwise } = &new[1] else { panic!("{:?}", new[1]) };
                assert_eq!((condition.left.clone(), condition.op), (format!("{}.succeeded", output(&new[0])), CondOp::IsTrue));
                assert!(then.is_empty() && else_ifs.is_empty() && otherwise.is_empty());
            } else {
                assert_eq!(new.len(), 1);
            }
        }
        assert!(crate::action::random_alphanumeric(64).chars().all(|c| crate::action::RANDOM_CHARS.contains(c)));
        // An RPC with its Postgres function: the function in camelCase and "Result", no suffix.
        assert_eq!(output(&picked("supabase_rpc_call", &[("function", "get_user_stats")])[0]), "getUserStatsResult");
        // An output already named stays; other actions are left as they are.
        let mut named = crate::action::new_call(crate::action::def("api_call").unwrap());
        named.output = "notes".into();
        assert_eq!(output(&crate::action::added(Action::Do(named))[0]), "notes");
        assert_eq!(output(&picked("stripe_payment", &[])[0]), "paymentId");
        // The catalogue no longer has the estimated names.
        assert_eq!(crate::action::def("cloud_function_call").unwrap().output, Some("cloudFunction"));
        assert_eq!(crate::action::def("supabase_edge_function_call").unwrap().output, Some("edgeFunction"));
    }

    #[test]
    fn payment_and_admob_outputs_are_numbered_within_their_flow() {
        let mut p = sample_project();
        let mut flows = vec![];
        for page in &mut p.pages {
            page.root.walk_mut(&mut |n| for f in &mut n.flows {
                if f.actions.iter().any(|a| matches!(a, Action::Do(c) if c.kind == "stripe_payment")) {
                    let more: Vec<Action> = f.actions.iter().filter(|a| matches!(a, Action::Do(c) if c.kind == "stripe_payment" || c.kind == "admob")).cloned().collect();
                    // The second ones inside a Conditional: the rank runs over the whole flow.
                    f.actions.push(Action::Conditional { condition: Condition::default(), then: more, else_ifs: vec![], otherwise: vec![] });
                    flows.push(n.id);
                }
            });
        }
        assert_eq!(flows.len(), 1);
        let code: String = crate::export::codegen::all_files(&p).into_iter().filter(|f| f.path.starts_with("lib/pages/") || f.path.starts_with("lib/components/")).map(|f| f.text).collect();
        for name in ["paymentId1", "paymentId2", "interstitialAdSuccess1", "interstitialAdSuccess2"] {
            assert!(code.contains(&format!("{name} ")), "{name}");
        }
        assert!(!code.contains("String paymentId = ''") && !code.contains("final interstitialAdSuccess ="));
        // Alone of their class, Braintree's and Razorpay's keep their names.
        assert!(code.contains("String transactionId = '';") && code.contains("String razorpayPaymentId = '';"));
        // Outside an exported flow a call has its own name.
        let Action::Do(stripe) = find_call(&p, "stripe_payment") else { panic!() };
        assert!(crate::action::dart_lines(&stripe, &crate::export::codegen::Gen::new(&p)).join("\n").starts_with("String paymentId = '';"));
    }

    fn find_call(p: &Project, kind: &str) -> Action {
        let mut found = None;
        for page in &p.pages {
            page.root.walk(&mut |n| for f in &n.flows {
                crate::action::walk(&f.actions, &mut |a| if matches!(a, Action::Do(c) if c.kind == kind) && found.is_none() { found = Some(a.clone()); });
            });
        }
        found.unwrap()
    }

    #[test]
    fn delete_data_and_upload_signature_use_the_projects_storage() {
        let p = sample_project();
        let files = actions_of(&p, 9302);
        assert_eq!(lines(&files[1], &p), "await FirebaseStorage.instance.refFromURL(fileUrl).delete();");
        assert_eq!(lines(&files[2], &p), "await deleteSupabaseFileFromPublicUrl(fileUrl);");
        let upload = lines(&files[0], &p);
        // Crop Exported Image off (a new action's): the signature's size.
        assert!(upload.contains("final uploadedSignatureUrlImage = await _signatures['9201']?.toPngBytes(height: "), "{upload}");
        let Action::Do(mut cropped) = files[0].clone() else { panic!() };
        cropped.params.insert("crop".into(), "true".into());
        assert!(crate::action::dart_lines(&cropped, &crate::export::codegen::Gen::new(&p)).join("\n").contains("_signatures['9201']?.toPngBytes();"));
        assert!(upload.contains("final uploadedSignatureUrl = await uploadData(getSignatureStoragePath(), uploadedSignatureUrlImage);"));
        let all = crate::export::codegen::all_files(&p);
        assert!(all.iter().any(|f| f.path == "lib/backend/firebase_storage/storage.dart"));
        assert!(all.iter().any(|f| f.path == "lib/core/upload_data.dart" && f.text.contains("'$pathPrefix/signature_$timestamp.png'")));
        assert!(all.iter().any(|f| f.path == "lib/backend/supabase/storage/storage.dart" && f.text.contains("Future deleteSupabaseFileFromPublicUrl(String publicUrl) async {")));
    }

    #[test]
    fn a_streaming_api_call_listens_and_its_subscription_can_be_cancelled() {
        let p = sample_project();
        let code = lines(&actions_of(&p, 9303)[0], &p);
        assert!(code.starts_with("final streamingApiResult = await ChatStreamCall.call(prompt: 'Hello');\nif (streamingApiResult.succeeded) {\n  final streamSubscription = streamingApiResult.streamedResponse?.stream"));
        assert!(code.contains("(onMessageInput) async { await action_blocks.onChunk(context, data: onMessageInput); }"));
        assert!(code.contains("ApiManager.instance.addActiveStreamingResponseSubscription(\n    'chat',\n    streamSubscription,\n  );"));
        assert_eq!(lines(&actions_of(&p, 9304)[0], &p), "await ApiManager.instance.cancelActiveStreamingResponseSubscription('chat');");
        let files = crate::export::codegen::all_files(&p);
        let api = files.iter().find(|f| f.path == "lib/backend/api_requests/api_calls.dart").unwrap();
        assert!(api.text.contains("isStreamingApi: true,") && api.text.contains("_activeStreamingResponseSubscriptions"));
        assert!(files.iter().any(|f| f.path == "lib/backend/api_requests/api_streaming.dart"));
        assert!(crate::setting::project_setup::dependency::model::detected_dependencies(&p).iter().any(|d| d.name == "fetch_client"));
        // Without streaming, api_calls.dart is as before.
        let mut plain = p.clone();
        plain.api_calls[0].streaming = false;
        let text = crate::editor::data::schema::api_file(&plain).unwrap().text;
        assert!(!text.contains("isStreamingApi") && !text.contains("api_streaming.dart"));
        // A streaming call can't be a Backend Query.
        let query = crate::editor::property::inspector::BackendQuery { kind: crate::editor::property::inspector::QueryKind::Api, source: "ChatStream".into(), ..Default::default() };
        assert!(crate::editor::property::inspector::query_errors(&p, &query).contains(&"A streaming API call can only be used as an API call action.".to_string()));
    }

    #[test]
    fn the_current_page_link_is_the_apps_deep_link_and_short_links_need_flutterflow_dynamic_links() {
        let p = sample_project();
        let share = actions_of(&p, 9305);
        assert_eq!(lines(&share[0], &p), "final currentPageLink = (() {\n  final uri = Uri.parse(ModalRoute.of(context)?.settings.name ?? '/');\n  return 'onlineactions://onlineactions.app${uri.path}${uri.hasQuery ? '?${uri.query}' : ''}${uri.hasFragment ? '#${uri.fragment}' : ''}';\n})();");
        let Action::Do(mut c) = share[0].clone() else { panic!() };
        c.params.insert("short".into(), "true".into());
        assert!(problems(&c, &p)[0].starts_with("Generate Current Page Link requires FlutterFlow Dynamic Links"));
        let mut q = p.clone();
        setting::app::ROUTING.set(&mut q, false);
        let Action::Do(c) = share[0].clone() else { panic!() };
        assert!(problems(&c, &q)[0].starts_with("Generate Current Page Link needs the app's deep link"));
    }

    #[test]
    fn group_chat_actions_call_ffchatmanager_with_the_originals_checks() {
        let p = sample_project();
        let chat = actions_of(&p, 9306);
        assert_eq!(lines(&chat[0], &p), "final groupChat = await ChatManager.instance.createChat(documentReferences(selectedUsers));\nChatManager.instance.currentChat = groupChat;\nif (ChatManager.instance.currentChat != null) { context.pushNamed(ChatRoom.routeName); }");
        let mut no_chat_page = p.clone();
        no_chat_page.pages.retain(|page| page.id != 9600);
        let Action::Do(create) = chat[0].clone() else { panic!() };
        assert!(problems(&create, &no_chat_page).iter().any(|m| m.starts_with("Navigate to Chat Page")));
        assert_eq!(lines(&chat[1], &p), "await ChatManager.instance.addGroupMembers(groupChat, documentReferences(selectedUsers));");
        assert_eq!(lines(&chat[2], &p), "await ChatManager.instance.removeGroupMembers(groupChat!, documentReferences(selectedUsers.first));");
        let files = crate::export::codegen::all_files(&p);
        assert!(files.iter().any(|f| f.path == "lib/core/chat/chat_manager.dart" && f.text.contains("import '/backend/backend.dart';")));
        assert!(files.iter().any(|f| f.path == "lib/auth/auth_util.dart" && f.text.contains("collection('users')")));
        let mut q = p.clone();
        q.collections.retain(|c| c.name != "chats");
        let Action::Do(c) = chat[0].clone() else { panic!() };
        assert_eq!(problems(&c, &q), vec!["\"chats\" collection does not exist in the project.".to_string()]);
        setting::auth::ENABLED.set(&mut q, false);
        assert_eq!(problems(&c, &q), vec!["Cannot have a chat action if the project does not have chat (or chat is not properly configured).".to_string()]);
        let Action::Do(mut add) = chat[1].clone() else { panic!() };
        add.params.remove("chat");
        assert_eq!(problems(&add, &p), vec!["Document variable in update group chat action is not properly set.".to_string()]);
    }

    /// Without the service it needs, each action says so (and the Firebase ones are written all the same).
    #[test]
    fn a_project_without_the_service_gets_a_clear_error() {
        let mut p = sample_project();
        for key in [&setting::firebase::PROJECT_ID, setting::auth::ENABLED.key(), setting::supabase::ENABLED.key()] {
            key.clear(&mut p);
        }
        let all: Vec<Action> = [9301, 9302, 9303, 9304, 9305, 9306].iter().flat_map(|b| actions_of(&p, *b)).collect();
        let messages: Vec<String> = all.iter().flat_map(|a| crate::action::problems(a, &p)).collect();
        for expected in [
            FIREBASE_SETUP,
            "Supabase Edge Function calls need Supabase: enable it in Settings -> Supabase.",
            "Supabase RPC calls need Supabase: enable it in Settings -> Supabase.",
            "Upload signature action for {owner} requires Firebase authentication to be enabled.",
            "The destination in Delete Data Action by {owner} is set to Firebase, but Firebase Auth is not enabled in the project.",
            "The destination in Delete Data Action by {owner} is set to Supabase, but Supabase is not enabled in the project.",
            "Cannot have a chat action if the project does not have chat (or chat is not properly configured).",
        ] {
            assert!(messages.iter().any(|m| m == expected), "{expected} missing from {messages:?}");
        }
        // Problems name the widget whose action it is, as FlutterFlow's ("Alert Dialog action for Button…", 7.2.41:
        // shots/chasse-bugs/ff/C4-1); they named the page.
        let names: Vec<String> = [9301u64, 9302, 9303, 9304, 9305, 9306].iter().filter_map(|id| p.pages[0].root.find(*id).map(|n| n.display_name())).collect();
        assert!(problems_of(&p).iter().any(|m| names.iter().any(|n| *m == format!("Upload signature action for {n} requires Firebase authentication to be enabled."))), "{:?}", problems_of(&p));
    }

    #[test]
    fn missing_definitions_and_arguments_are_reported() {
        let p = sample_project();
        let mut c = crate::action::new_call(crate::action::def("cloud_function_call").unwrap());
        assert_eq!(problems(&c, &p), vec!["Action refers to cloud function that does not exist".to_string()]);
        c.params.insert("name".into(), "addNumbers".into());
        c.output.clear();
        assert_eq!(problems(&c, &p), vec!["Cloud Function argument \"a\" is not specified.".to_string(), "Cloud Function argument \"b\" is not specified.".into(), "Cloud Function call addNumbers output variable name is not specified.".into()]);
        let mut e = crate::action::new_call(crate::action::def("supabase_edge_function_call").unwrap());
        assert_eq!(problems(&e, &p), vec!["Edge Function not selected.".to_string()]);
        e.params.insert("name".into(), "gone".into());
        assert_eq!(problems(&e, &p), vec!["Edge Function \"gone\" not found.".to_string()]);
        let mut r = crate::action::new_call(crate::action::def("supabase_rpc_call").unwrap());
        assert_eq!(problems(&r, &p), vec!["Postgres function not selected.".to_string()]);
        r.params.insert("function".into(), "add_numbers".into());
        assert_eq!(problems(&r, &p), vec!["Postgres function argument \"a\" is not specified.".to_string()]);
        let cancel = crate::action::new_call(crate::action::def("cancel_streaming_response").unwrap());
        assert_eq!(problems(&cancel, &p).len(), 1);
        let mut api = crate::action::new_call(crate::action::def("api_call").unwrap());
        api.params.insert("call".into(), "Nope".into());
        assert_eq!(problems(&api, &p), vec!["API call not found in API configuration.".to_string()]);
        // Nothing is written for an action missing what it calls.
        for call in [&c, &e, &r] {
            let mut empty = call.clone();
            empty.params.clear();
            assert!(crate::action::dart_lines(&empty, &crate::export::codegen::Gen::new(&p)).is_empty(), "{}", call.kind);
        }
    }

    /// The agent reads and writes them as any catalogue action, its arguments checked against what they call.
    #[test]
    fn the_agent_reads_and_writes_them() {
        let p = sample_project();
        let page = crate::ai::dsl::page_to_dart(&p, &p.pages[0]);
        assert!(page.contains("'kind': 'cloud_function_call'") && page.contains("'arg:a': '1'") && page.contains("'on_message': 'onChunk'"), "{page}");
        let (read, _) = crate::ai::dsl::page_from_dart(&page, &p, Some(p.pages[0].id)).unwrap();
        assert_eq!(read.root, p.pages[0].root);
        let wrong = page.replacen("'arg:a': '1'", "'arg:x': '1'", 1);
        let errors = crate::ai::dsl::page_from_dart(&wrong, &p, Some(p.pages[0].id)).unwrap_err();
        assert!(errors.iter().any(|e| e.message.contains("addNumbers has no parameter 'x'")), "{:?}", errors.iter().map(|e| &e.message).collect::<Vec<_>>());
        let formats = crate::ai::dsl::formats::actions();
        for kind in KINDS {
            assert!(formats.contains(&format!("- {kind} (")), "{kind}");
        }
        assert!(formats.contains("on_message, on_error, on_close"));
    }
}
