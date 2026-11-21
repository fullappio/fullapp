//! Offline UI review: run the real egui layout and rasterize its meshes on the CPU.
//! These images check layout, not native-window integration or original-app parity.
use crate::app::{Editing, FlowApp, LeftTab, View};
use egui::{ColorImage, Context, TextureId};
use std::{collections::HashMap, path::Path};

// Synthetic protocol replay for layout review, never a live agent execution.
fn agent_chat_fixture(working: bool, failed: bool) -> Vec<crate::ai_builder::Line> {
    use crate::ai_builder::{append_lines, line, parse, Agent, Role};
    let mut chat = vec![line(Role::User, "Connecter les App States, les types de données et Firebase."),
        line(Role::Agent, "Je vais vérifier les App States, les types de données et Firebase, puis raccorder les éléments manquants.")];
    for i in 0..20 {
        let event = serde_json::json!({"type":"item.completed","item":{"type":"command_execution","id":format!("shell-{i}"),
            "command":format!("rtk read fullapp/project-{i}.json"),"aggregated_output":"Project inspection complete.","exit_code":0}});
        append_lines(&mut chat, parse(Agent::Codex, &event.to_string()), false);
    }
    for (i, tool) in ["live_status", "live_pending_pushes", "get_active_project", "local_run_status"].iter().enumerate() {
        let event = serde_json::json!({"type":"item.completed","item":{"type":"mcp_tool_call","id":format!("mcp-{i}"),
            "server":"flutterflow","tool":tool,"arguments":{},"result":{"content":[{"type":"text","text":"Project details are available here when expanded."}]},"status":"completed"}});
        append_lines(&mut chat, parse(Agent::Codex, &event.to_string()), false);
    }
    chat.push(line(Role::Agent, "Le projet contient actuellement les écrans. Je vais créer les modèles et les relier aux écrans et aux actions de sauvegarde."));
    for i in 0..14 {
        let event = serde_json::json!({"type":if working && i == 13 {"item.started"}else{"item.completed"},
            "item":{"type":"command_execution","id":format!("edit-{i}"),"command":format!("rtk read fullapp/model-{i}.json"),
                "aggregated_output":if failed && i == 13 {"Unable to read the project file."} else {"Model checked."},
                "exit_code":if failed && i == 13 {1}else{0}}});
        append_lines(&mut chat, parse(Agent::Codex, &event.to_string()), false);
    }
    if failed { chat.push(line(Role::Error, "La vérification a échoué. Ouvrez le groupe de commandes pour consulter le détail.")); }
    chat
}

fn agent_chat_subject_fixture() -> Vec<crate::ai_builder::Line> {
    use crate::ai_builder::{append_lines, line, parse, Agent, Role};
    let mut chat = vec![line(Role::User, "Vérifier puis modifier Home et les fichiers du projet."),
        line(Role::Agent, "Je vérifie le projet avant de mettre Home à jour.")];
    for (i, name, input) in [
        (0,"Read",serde_json::json!({"file_path":"lib/pages/home.dart"})),
        (1,"Grep",serde_json::json!({"pattern":"Home"})),
        (2,"Read",serde_json::json!({"file_path":"lib/models/profile.dart"})),
        (3,"Edit",serde_json::json!({"file_path":"lib/pages/home.dart"})),
        (4,"project_open_screen",serde_json::json!({"screen":"Home"})),
        (5,"project_edit_widgets",serde_json::json!({"edits":[{"target":"Home"},{"target":"Home"}]})),
        (6,"project_edit_actions",serde_json::json!({"edits":[{"target":"Home"}]})),
        (7,"project_local_run_status",serde_json::json!({})),
        (8,"project_local_run_status",serde_json::json!({})),
    ] {
        let id=format!("subject-{i}");
        let start=serde_json::json!({"type":"assistant","message":{"content":[{"type":"tool_use","id":id,"name":name,"input":input}]}});
        let finish=serde_json::json!({"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":id,"content":"Checked.","is_error":i==6}]}});
        append_lines(&mut chat,parse(Agent::Claude,&start.to_string()),false);
        append_lines(&mut chat,parse(Agent::Claude,&finish.to_string()),false);
    }
    chat.push(line(Role::Agent,"Les lectures, les modifications et les contrôles restent consultables dans chaque groupe."));
    chat
}

/// Synthetic verification content, not another claimed FlutterFlow screen.
pub(crate) fn scaffold_fixture() -> crate::model::Project {
    use crate::model::*;
    let mut project = Project::blank("Scaffold Options");
    let mut safe = Page::new("SafePage");
    let mut edge = Page::new("EdgePage");
    for page in [&mut safe, &mut edge] {
        page.root.children = vec![Node::new(Kind::Text).with(|p| { *p.text_mut() = page.name.clone(); *p.font_size_mut() = 24.0; }),
            Node::new(Kind::TextField).with(|p| *p.hint_mut() = "Keyboard check".into()),
            Node::new(Kind::Button).with(|p| *p.text_mut() = "Back".into()).on_tap(Action::NavigateBack)];
    }
    edge.safe_area = false;
    edge.hide_keyboard_on_tap = false;
    project.pages[0].app_bar = None;
    project.pages[0].exclude_background_dismiss_from_accessibility = true;
    project.pages[0].disable_android_back_button = true;
    project.pages[0].disable_resize_to_avoid_bottom_inset = true;
    project.pages[0].root.children = vec![Node::new(Kind::Text).with(|p| { *p.text_mut() = "Scaffold options".into(); *p.font_size_mut() = 24.0; }),
        Node::new(Kind::TextField).with(|p| *p.hint_mut() = "Keyboard check".into()),
        Node::new(Kind::Button).with(|p| *p.text_mut() = "Open safe page".into()).on_tap(Action::NavigateTo { page: safe.id }),
        Node::new(Kind::Button).with(|p| *p.text_mut() = "Open edge page".into()).on_tap(Action::NavigateTo { page: edge.id })];
    project.pages.extend([safe, edge]);
    for mask in 0..16 {
        let mut page = Page::new(&format!("Mask{mask}Page"));
        page.safe_area = false;
        page.safe_area_edges = Some(SafeAreaEdges { left: mask & 1 != 0, top: mask & 2 != 0, right: mask & 4 != 0, bottom: mask & 8 != 0 });
        page.root.children = vec![Node::new(Kind::Text).with(|p| { *p.text_mut() = format!("Independent edges {mask}"); *p.font_size_mut() = 24.0; })];
        project.pages.push(page);
    }
    project
}

/// Verification fixture only; none of these pages is claimed as an original screen.
pub(crate) fn component_parameters_fixture() -> crate::model::Project {
    use crate::{bindings::{Binding, Input, Source}, model::*};
    let mut project = Project::blank("Component parameter verification");
    project.pages[0].app_bar = None;
    project.pages[0].params.push(Variable::new("title", VarType::String, "Page parameter"));
    project.app_state.push(Variable::new("caption", VarType::String, "App driven component"));
    let mut token = Variable::new("spacingOptions", VarType::Integer, "[12,24,48]");
    token.is_list = true;
    project.design_tokens.push(token);
    let mut component = Component { id:new_id(), name:"ParameterCard".into(), root:Node::new(Kind::Column) };
    component.root.inspector.component_parameters = vec![
        Variable::new("title", VarType::String, "Default component"),
        Variable::new("cardWidth", VarType::Double, "170"),
    ];
    let binding = |id, name:&str, ty| {
        let mut b = Binding::new(Source::ComponentParameter, name); b.page=Some(id); b.ty=Some(ty); b
    };
    let mut text = Node::new(Kind::Text); *text.props.text_mut()="Unresolved parameter".into();
    text.props.bindings.insert("text".into(),binding(component.id,"title",VarType::String));
    let mut box_node = Node::new(Kind::Container).with(|p| {
        p.width_mode=SizeMode::Fixed; p.height_mode=SizeMode::Fixed; p.width=80.0; p.height=12.0;
        *p.fill_mut()=ColorRef::Custom([75,57,239,255]);
    });
    box_node.props.bindings.insert("width".into(),binding(component.id,"cardWidth",VarType::Double));
    let mut height = Binding::new(Source::DesignToken,"spacingOptions");
    height.ty=Some(VarType::Double); height.operation="Item at Index".into();
    height.args.insert("index".into(),Input::literal(VarType::Integer,"1"));
    box_node.props.bindings.insert("height".into(),height);
    component.root.children=vec![text,box_node];
    let instance = |name:&str| { let mut n=Node::new(Kind::ComponentRef); n.name=name.into(); *n.props.component_mut()=component.id; n };
    let mut first=instance("FirstInstance");
    first.inspector.component_arguments.insert("title".into(),Input::literal(VarType::String,"First component"));
    first.inspector.component_arguments.insert("cardWidth".into(),Input::literal(VarType::Double,"140"));
    let mut second=instance("SecondInstance");
    let mut caption=Input::literal(VarType::String,""); caption.variable=Some(Box::new(Binding::new(Source::AppState,"caption")));
    second.inspector.component_arguments.insert("title".into(),caption);
    second.inspector.component_arguments.insert("cardWidth".into(),Input::literal(VarType::Double,"230"));
    let default=instance("DefaultInstance");
    let mut wrapper=Component { id:new_id(), name:"NestedParameterCard".into(), root:Node::new(Kind::Column) };
    wrapper.root.inspector.component_parameters=component.root.inspector.component_parameters.clone();
    let mut nested=instance("NestedChild");
    for (name,ty) in [("title",VarType::String),("cardWidth",VarType::Double)] {
        let mut value=Input::literal(ty,""); value.variable=Some(Box::new(binding(wrapper.id,name,ty)));
        nested.inspector.component_arguments.insert(name.into(),value);
    }
    wrapper.root.children.push(nested);
    let mut outer=Node::new(Kind::ComponentRef); outer.name="NestedInstance".into(); *outer.props.component_mut()=wrapper.id;
    outer.inspector.component_arguments.insert("title".into(),Input::literal(VarType::String,"Nested component"));
    outer.inspector.component_arguments.insert("cardWidth".into(),Input::literal(VarType::Double,"260"));
    project.components=vec![component,wrapper];
    project.pages[0].root.children=vec![first,second,default,outer];
    project
}

/// Verification fixture only; none of these pages is claimed as an original screen.
pub(crate) fn opacity_fixture() -> crate::model::Project {
    use crate::{bindings::{Binding, Source}, model::*};
    let mut project = Project::blank("Opacity Probe");
    project.app_state.push(Variable::new("alpha", VarType::Double, "1.0"));
    project.app_state.push(Variable::new("fadeDuration", VarType::Double, "300.0"));
    project.app_state.push(Variable::new("hits", VarType::Integer, "0"));
    let mut sample = Node::new(Kind::Container).with(|p| {
        p.width_mode = SizeMode::Fixed; p.width = 160.0;
        p.height_mode = SizeMode::Fixed; p.height = 100.0;
        *p.fill_mut() = ColorRef::Custom([220, 40, 40, 255]);
        p.opacity.value.variable = Some(Box::new(Binding::new(Source::AppState, "alpha")));
        p.opacity.set_animated(true);
        p.opacity.animation.as_mut().unwrap().duration.variable = Some(Box::new(Binding::new(Source::AppState, "fadeDuration")));
    });
    sample.inspector.testing_key = "fade-target".into();
    sample = sample.on_tap(Action::UpdateAppState { variable: "hits".into(), op: StateOp::Increment, value: "1".into(), index: String::new() });
    let static_sample = Node::new(Kind::Container).with(|p| {
        p.width_mode = SizeMode::Fixed; p.width = 160.0;
        p.height_mode = SizeMode::Fixed; p.height = 60.0;
        *p.fill_mut() = ColorRef::Custom([40, 80, 220, 255]);
        p.opacity.value.value = "0.25".into();
    });
    project.pages[0].app_bar = None;
    project.pages[0].root.children = vec![Node::new(Kind::Text).with(|p| *p.text_mut() = "Opacity probe".into()), sample, static_sample,
        Node::new(Kind::Button).with(|p| *p.text_mut() = "Fade to zero".into()).on_tap(Action::UpdateAppState { variable: "alpha".into(), op: StateOp::Set, value: "0.0".into(), index: String::new() }),
        Node::new(Kind::Button).with(|p| *p.text_mut() = "Restore opacity".into()).on_tap(Action::UpdateAppState { variable: "alpha".into(), op: StateOp::Set, value: "1.0".into(), index: String::new() })];
    let mut page = Page::new("PageOpacity");
    page.opacity.value.variable = Some(Box::new(Binding::new(Source::AppState, "alpha")));
    page.opacity.set_animated(true);
    page.root.children.push(Node::new(Kind::Text).with(|p| *p.text_mut() = "Page opacity probe".into()));
    project.pages.push(page);
    project
}

pub fn run(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    let tabs = [LeftTab::Pages, LeftTab::Palette, LeftTab::Search, LeftTab::Components,
        LeftTab::Storyboard, LeftTab::TestMode, LeftTab::DataTypes, LeftTab::AppState, LeftTab::Media,
        LeftTab::Theme, LeftTab::Settings, LeftTab::ApiCalls, LeftTab::AppEvents,
        LeftTab::AiAgents, LeftTab::TestPilot, LeftTab::Firestore,
        LeftTab::CloudFunctions, LeftTab::CustomCode];
    let mut cases: Vec<(String, LeftTab, Option<usize>)> = tabs.into_iter()
        .map(|t| (format!("{t:?}"), t, None)).collect();
    cases.extend(["Storyboard-New-Pages", "Storyboard-Search", "Storyboard-Connected-Only",
        "Storyboard-Zoom-Max", "Storyboard-Zoom-Min", "Storyboard-Focus",
        "Storyboard-Hidden-Pages", "Storyboard-Authentication", "Storyboard-Action-Source",
        "Storyboard-Components", "Storyboard-Crossings", "Storyboard-Connections-Overview",
        "Storyboard-Connections-Selected", "Storyboard-Connections-Focus", "Storyboard-Connections-Hidden",
        "Storyboard-Connections-Active-Edge", "Storyboard-Connections-Overview-Long",
        "Storyboard-Connections-Overview-Long-Selected"]
        .into_iter().map(|name| (name.into(), LeftTab::Storyboard, None)));
    cases.extend(["Pages-Overview", "Pages-Overview-Filtered", "Pages-Overview-Empty",
        "Pages-Overview-Dark", "Pages-Overview-Long-Names"]
        .into_iter().map(|name| (name.into(), LeftTab::Pages, None)));
    cases.extend(["Canvas-Controls", "Canvas-Frame-Off", "Canvas-Status-Off", "Canvas-Keyboard-IOS",
        "Canvas-Keyboard-Dark", "Canvas-Keyboard-Android", "Canvas-Keyboard-iPad-Portrait", "Canvas-Keyboard-iPad-Landscape"]
        .into_iter().map(|name| (name.into(), LeftTab::Pages, None)));
    cases.extend(crate::settings::SECTIONS.iter().enumerate().map(|(i, _)|
        (format!("Settings-{i:02}"), LeftTab::Settings, Some(i))));
    cases.extend([("Dashboard".into(), LeftTab::Pages, None),
        ("Dashboard-List".into(), LeftTab::Pages, None),
        ("Dashboard-Light".into(), LeftTab::Pages, None),
        ("Dashboard-Search".into(), LeftTab::Pages, None),
        ("Dashboard-Empty-Search".into(), LeftTab::Pages, None),
        // Verification fixtures: the local marketplace (whatever this computer's library holds).
        ("Dashboard-Templates-Apps".into(), LeftTab::Pages, None),
        ("Dashboard-Templates-Pages".into(), LeftTab::Pages, None),
        ("Dashboard-Templates-Components".into(), LeftTab::Pages, None),
        ("Home-AI-App".into(), LeftTab::Pages, None),
        ("Home-AI-Page".into(), LeftTab::Pages, None),
        ("Home-AI-Component".into(), LeftTab::Pages, None),
        ("Home-AI-Content".into(), LeftTab::Pages, None),
        ("Home-AI-Setup".into(), LeftTab::Pages, None),
        ("Home-AI-Sound".into(), LeftTab::Pages, None),
        ("Home-AI-Image".into(), LeftTab::Pages, None),
        ("Home-AI-Creating".into(), LeftTab::Pages, None),
        ("Home-AI-Creating-Later".into(), LeftTab::Pages, None),
        ("Home-AI-Creating-Live".into(), LeftTab::Pages, None),
        ("Home-AI-Creating-Stalled".into(), LeftTab::Pages, None),
        ("Home-AI-Ready".into(), LeftTab::Pages, None),
        ("Home-AI-Failed".into(), LeftTab::Pages, None),
        ("Enums".into(), LeftTab::DataTypes, None),
        ("Environment".into(), LeftTab::AppState, None),
        ("Constants".into(), LeftTab::AppState, None),
        ("Theme-Typography".into(), LeftTab::Theme, None),
        ("Theme-Widgets".into(), LeftTab::Theme, None),
        ("Theme-Dark".into(), LeftTab::Theme, None),
        ("Parity-Theme-Widgets".into(), LeftTab::Theme, None),
        ("Parity-Theme-Editor".into(), LeftTab::Theme, None),
        ("Parity-Theme-Editor-Dark".into(), LeftTab::Theme, None),
        ("Parity-Theme-Tokens".into(), LeftTab::Theme, None),
        ("Parity-Widget-Inspector".into(), LeftTab::Pages, None),
        ("Responsive-Mobile".into(), LeftTab::Pages, None),
        ("Responsive-Tablet".into(), LeftTab::Pages, None),
        ("Responsive-Landscape".into(), LeftTab::Pages, None),
        ("Responsive-Desktop".into(), LeftTab::Pages, None),
        ("Responsive-All-Hidden".into(), LeftTab::Pages, None),
        ("Responsive-Builder-Hidden".into(), LeftTab::Pages, None),
        ("Responsive-Breakpoints".into(), LeftTab::Theme, None),
        ("Parity-Test-Group".into(), LeftTab::TestPilot, None),
        ("Parity-Test-Parameters".into(), LeftTab::TestPilot, None),
        ("Parity-Test-Parameters-Empty".into(), LeftTab::TestPilot, None),
        ("Parity-Test-History".into(), LeftTab::TestPilot, None),
        ("Parity-Test-Legacy".into(), LeftTab::TestPilot, None),
        ("Parity-Versions".into(), LeftTab::Pages, None),
        ("Firestore-filled".into(), LeftTab::Firestore, None),
        ("CustomCode-filled".into(), LeftTab::CustomCode, None),
        ("Custom-Code".into(), LeftTab::CustomCode, None),
        ("Custom-Definition".into(), LeftTab::CustomCode, None),
        ("Custom-UsedBy".into(), LeftTab::CustomCode, None),
        ("Custom-Flow".into(), LeftTab::Pages, None),
        ("Custom-Widget".into(), LeftTab::Pages, None),
        ("Custom-Palette".into(), LeftTab::Palette, None),
        ("CloudFunctions-filled".into(), LeftTab::CloudFunctions, None),
        ("Media-filled".into(), LeftTab::Media, None),
        ("Images-Cover".into(), LeftTab::Pages, None),
        ("Images-Contain".into(), LeftTab::Pages, None),
        ("Images-Fill".into(), LeftTab::Pages, None),
        ("Images-Preview".into(), LeftTab::Pages, None),
        ("Agent-panel".into(), LeftTab::Pages, None)]);
    for (i, section) in crate::settings::SECTIONS.iter().enumerate() {
        let count = match section.name {
            "Firebase" => 3,
            "Project Dependencies" | "Supabase" => 4,
            "Collaboration" | "Permissions" => 3,
            "App Assets" | "Nav Bar & App Bar" | "Walkthroughs" => 2,
            _ => 1,
        };
        for tab in 1..count { cases.push((format!("Settings-{i:02}-tab{tab}"), LeftTab::Settings, Some(i))); }
        if section.fields.first().is_some_and(|f| f.key.ends_with(".enabled")) {
            cases.push((format!("Settings-{i:02}-enabled"), LeftTab::Settings, Some(i)));
        }
    }
    for i in 0..4 { cases.push((format!("Preview-{i}"), LeftTab::Pages, None)); }
    // Verification fixture only: widgets left open in a preview (a menu, a tooltip, a failed
    // field, a date range); not an original screen.
    cases.push(("Preview-Open-Widgets".into(), LeftTab::Pages, None));
    // Verification fixture: a FlutterFlow "Download Project YAMLs" archive read back (the one
    // named by FULLAPP_FF_ARCHIVE, else the rebuild's own export of the Travel App), each page.
    for i in 0..4 { cases.push((format!("Imported-FlutterFlow-{i}"), LeftTab::Pages, None)); }
    cases.extend(["Native-Preview-Zoom-Quarter", "Native-Preview-Zoom-Default", "Native-Preview-Zoom-Double"]
        .into_iter().map(|name| (name.into(), LeftTab::Pages, None)));
    cases.extend([
        ("AI-Chat-Collapsed".into(), LeftTab::Pages, None),
        ("AI-Chat-Expanded".into(), LeftTab::Pages, None),
        ("AI-Chat-Working".into(), LeftTab::Pages, None),
        ("AI-Chat-Failed".into(), LeftTab::Pages, None),
        ("AI-Chat-Docked".into(), LeftTab::Pages, None),
        ("AI-Chat-Subjects".into(), LeftTab::Pages, None),
        ("Settings-00-dynamic".into(),LeftTab::Settings,Some(0)),
        ("Settings-01-loaded".into(),LeftTab::Settings,Some(1)),
        ("Settings-01-tab1-dark".into(),LeftTab::Settings,Some(1)),
        ("Settings-03-filled".into(),LeftTab::Settings,Some(3)),
        ("Settings-03-tab1-filled".into(),LeftTab::Settings,Some(3)),
    ]);
    if std::env::args().any(|a|a=="--project-setup-only") {
        cases.retain(|(_,_,s)|s.is_some_and(|i| matches!(i,4|6|8|9|10|25)));
    }
    if std::env::args().any(|a|a=="--settings-completion-only") {
        cases.retain(|(_,_,s)|s.is_some_and(|s|s<4));
    }
    let settings_only = std::env::args().any(|a| a == "--settings-only");
    if settings_only {
        cases.retain(|(_, _, section)| section.is_some());
        let bottoms: Vec<_> = cases.iter().map(|(n, t, s)| (format!("{n}-bottom"), *t, *s)).collect();
        cases.extend(bottoms);
    }
    if std::env::args().any(|a| a == "--panel-parity-only") {
        cases = crate::panel_parity::cases().into_iter().map(|(name, tab)| (name.to_string(), tab, None)).collect();
    }
    if let Some(filter) = std::env::args().collect::<Vec<_>>().windows(2)
        .find(|a| a[0] == "--audit-filter").map(|a| a[1].clone()) {
        cases.retain(|(name, _, _)| name.contains(&filter));
    }
    if std::env::args().any(|a|a=="--translations-only") {
        let index = crate::settings::SECTIONS.iter().position(|s|s.name=="Languages").unwrap();
        cases = ["Languages-empty", "Languages-overview", "Languages-page", "Languages-permissions", "Languages-preset", "Languages-picker", "Languages-translate"].iter().map(|name| (name.to_string(), LeftTab::Settings, Some(index))).collect();
    }
    if std::env::args().any(|a| a == "--setup-pages-only") {
        cases.clear();
        for (section, names) in [
            ("Platforms", vec!["Platforms-top", "Platforms-bottom"]),
            ("Permissions", vec!["Permissions-top", "Permissions-bottom"]),
            ("Project Dependencies", vec!["Dependencies-libraries", "Dependencies-custom", "Dependencies-classes", "Dependencies-packages", "Dependencies-dialog"]),
        ] {
            let index = crate::settings::SECTIONS.iter().position(|s| s.name == section).unwrap();
            cases.extend(names.into_iter().map(|name| (name.to_string(), LeftTab::Settings, Some(index))));
        }
    }
    if std::env::args().any(|a| a == "--deployment-pages-only") {
        cases.clear();
        for (section, names) in [
            ("Dev Environments", vec!["Deploy-Env-empty", "Deploy-Env-values", "Deploy-Env-dialog"]),
            ("Authentication", vec!["Deploy-Auth-off", "Deploy-Auth-firebase", "Deploy-Auth-supabase", "Deploy-Auth-custom"]),
            ("Push Notifications", vec!["Deploy-Push-off", "Deploy-Push-on"]),
            ("Mobile Deployment", vec!["Deploy-Mobile-top", "Deploy-Mobile-bottom"]),
            ("Web Deployment", vec!["Deploy-Web-top", "Deploy-Web-bottom", "Deploy-Web-disabled", "Deploy-Web-restricted-bottom"]),
            ("Publish as Library", vec!["Deploy-Library", "Deploy-Library-values", "Deploy-Library-dialog"]),
        ] {
            let index = crate::settings::SECTIONS.iter().position(|s| s.name == section).unwrap();
            cases.extend(names.into_iter().map(|name| (name.to_string(), LeftTab::Settings, Some(index))));
        }
    }
    if std::env::args().any(|a| a == "--general-pages-only") {
        cases.clear();
        for (section, names) in [
            (0, vec!["General-Details-top", "General-Details-bottom"]),
            (1, vec!["General-Assets-top", "General-Assets-bottom"]),
            (2, vec!["General-Bars-off", "General-Bars-default", "General-Bars-google-bottom", "General-Bars-floating-bottom"]),
            (3, vec!["General-Tours-empty", "General-Tours-list", "General-Tours-editor", "General-Tours-pick", "General-Tours-preview", "General-Tours-name-error", "General-Tours-duplicate-error", "General-Tours-target-error"]),
        ] {
            cases.extend(names.into_iter().map(|name| (name.to_string(), LeftTab::Settings, Some(section))));
        }
    }
    if std::env::args().any(|a| a == "--integration-pages-only") {
        cases.clear();
        for (section, names) in [
            ("Firebase", vec!["Integration-Firebase", "Integration-Firebase-short-id", "Integration-Firebase-create", "Integration-Firebase-bottom"]),
            ("Supabase", vec!["Integration-Supabase-oauth", "Integration-Supabase-keys", "Integration-Supabase-tables-bottom", "Integration-Supabase-tables-clear"]),
            ("Setup", vec!["Integration-Setup-off", "Integration-Setup-on", "Integration-Setup-on-bottom", "Integration-Setup-fingerprint-error"]),
            ("Links", vec!["Integration-Links", "Integration-Links-dialog"]),
            ("Analytics", vec!["Integration-Analytics", "Integration-Analytics-bottom"]),
            ("Stripe", vec!["Integration-Stripe-off", "Integration-Stripe-on", "Integration-Stripe-on-bottom"]),
            ("RevenueCat", vec!["Integration-RevenueCat-off", "Integration-RevenueCat-on"]),
        ] {
            let index = crate::settings::SECTIONS.iter().position(|s| s.name == section).unwrap();
            cases.extend(names.into_iter().map(|name| (name.to_string(), LeftTab::Settings, Some(index))));
        }
    }
    if std::env::args().any(|a| a == "--provider-pages-only") {
        cases.clear();
        for name in crate::provider_pages::NAMES {
            let index = crate::settings::SECTIONS.iter().position(|s| s.name == name).unwrap();
            for state in ["off", "on"] {
                cases.push((format!("Provider-{name}-{state}"), LeftTab::Settings, Some(index)));
            }
        }
        for (name, state) in [("Braintree", "production"), ("Braintree", "on-bottom"), ("Razorpay", "production"), ("SQLite", "read"), ("SQLite", "read-bottom"), ("SQLite", "update"), ("SQLite", "invalid"), ("Algolia", "selected"), ("Gemini", "unconfirmed"), ("Gemini", "confirmed"), ("GitHub", "invalid"), ("GitHub", "git-url")] {
            let index = crate::settings::SECTIONS.iter().position(|s| s.name == name).unwrap();
            cases.push((format!("Provider-{name}-{state}"), LeftTab::Settings, Some(index)));
        }
    }
    if std::env::args().any(|arg| arg == "--left-pages-only") {
        cases = [
            ("Storyboard", LeftTab::Storyboard), ("Storyboard-unconnected", LeftTab::Storyboard),
            ("TestMode", LeftTab::TestMode), ("AppState", LeftTab::AppState), ("Constants", LeftTab::AppState),
            ("API-define", LeftTab::ApiCalls), ("API-advanced", LeftTab::ApiCalls), ("API-group", LeftTab::ApiCalls),
            ("Media", LeftTab::Media), ("Media-filled", LeftTab::Media),
            ("CloudFunctions", LeftTab::CloudFunctions), ("CloudFunctions-filled", LeftTab::CloudFunctions), ("CloudFunctions-configured", LeftTab::CloudFunctions),
            ("TestPilot", LeftTab::TestPilot), ("Pilot-definition", LeftTab::TestPilot),
            ("Parity-Test-Parameters", LeftTab::TestPilot), ("Parity-Test-History", LeftTab::TestPilot),
            ("Agents-empty", LeftTab::AiAgents), ("AiAgents", LeftTab::AiAgents), ("Agents-google", LeftTab::AiAgents),
            ("Events-empty", LeftTab::AppEvents), ("AppEvents", LeftTab::AppEvents), ("Events-data", LeftTab::AppEvents),
            ("Events-short-name", LeftTab::AppEvents), ("Events-consecutive-spaces", LeftTab::AppEvents),
            ("Theme", LeftTab::Theme), ("Theme-Dark", LeftTab::Theme),
            ("Theme-Typography", LeftTab::Theme), ("Theme-Widgets", LeftTab::Theme),
        ].into_iter().map(|(name, tab)| (name.into(), tab, None)).collect();
    }
    if std::env::args().any(|arg| arg == "--sidebar-reference-only") {
        cases = [
            ("TestMode", LeftTab::TestMode), ("TestMode-error", LeftTab::TestMode),
            ("Firestore", LeftTab::Firestore), ("Firestore-filled", LeftTab::Firestore),
            ("DataTypes", LeftTab::DataTypes), ("Enums", LeftTab::DataTypes),
            ("AppState", LeftTab::AppState), ("Constants", LeftTab::AppState),
            ("API-define", LeftTab::ApiCalls), ("API-group", LeftTab::ApiCalls),
            ("API-advanced", LeftTab::ApiCalls), ("API-response", LeftTab::ApiCalls), ("API-variables", LeftTab::ApiCalls),
            ("Media-filled", LeftTab::Media), ("CloudFunctions", LeftTab::CloudFunctions),
            ("CloudFunctions-filled", LeftTab::CloudFunctions), ("CloudFunctions-package", LeftTab::CloudFunctions), ("TestPilot", LeftTab::TestPilot),
            ("Pilot-definition", LeftTab::TestPilot), ("Parity-Test-Parameters-Empty", LeftTab::TestPilot),
            ("Parity-Test-History", LeftTab::TestPilot), ("Agents-empty", LeftTab::AiAgents),
            ("AiAgents", LeftTab::AiAgents), ("AppEvents", LeftTab::AppEvents),
            ("CustomCode-filled", LeftTab::CustomCode),
        ].into_iter().map(|(name, tab)| (name.into(), tab, None)).collect();
    }
    let mut records = vec![];
    if std::env::args().any(|arg| arg == "--builder-panels-only") {
        cases = [("Palette", LeftTab::Palette), ("Palette-list", LeftTab::Palette),
            ("Components", LeftTab::Components), ("Pages", LeftTab::Pages),
            ("Pages-filtered", LeftTab::Pages), ("Pages-components", LeftTab::Pages),
            ("Widget-Tree", LeftTab::Pages), ("Widget-Tree-filtered", LeftTab::Pages),
            ("Search", LeftTab::Search), ("Search-results", LeftTab::Search),
            ("Search-no-matches", LeftTab::Search), ("Search-filtered-no-matches", LeftTab::Search)]
            .into_iter().map(|(name, tab)| (name.into(), tab, None)).collect();
    }
    if std::env::args().any(|arg| arg == "--widget-editor-only") {
        cases = [("Editor-Selected", LeftTab::Pages), ("Editor-Bound", LeftTab::Pages),
            ("Editor-Tree-Locked", LeftTab::Pages), ("Editor-Tree-Search", LeftTab::Pages),
            ("Editor-Variables", LeftTab::Pages), ("Editor-Palette", LeftTab::Palette),
            ("Editor-Palette-ConditionalBuilder", LeftTab::Palette)]
            .into_iter().map(|(name, tab)| (name.into(), tab, None)).collect();
    }
    if std::env::args().any(|arg| arg == "--variable-sources-only") {
        cases = ["All", "Double", "Responsive", "Conditional", "Inline", "Random", "Function", "Remote", "Sample", "SampleImage", "Focus"]
            .into_iter().map(|name| (format!("Editor-Variables-{name}"), LeftTab::Pages, None)).collect();
    }
    if std::env::args().any(|arg|arg=="--object-inspector-only") {
        cases = ["Properties", "Additional", "Actions-TextField", "Actions-Checkbox", "Backend-Empty", "Backend-Collection",
            "Backend-Collection-bottom", "Backend-Document", "Backend-API", "Backend-Supabase", "Backend-SQLite", "Backend-Algolia", "Backend-Cache-bottom",
            "Dynamic", "Dynamic-Configured", "Animations-Fade", "Animations-Fade-bottom", "Animations-Move", "Animations-Scale", "Animations-Shake", "Animations-Tint", "Animations-Flip", "Animations-Blur", "Animations-Quint", "Backend-Pagination", "Documentation", "Page-State", "Component-State", "Component-Parameters", "Component-Instance"]
            .into_iter().map(|name|(format!("Object-{name}"),LeftTab::Pages,None)).collect();
    }
    if std::env::args().any(|arg|arg=="--scaffold-only") {
        cases = ["Scaffold-Properties", "Scaffold-Properties-Enabled", "Scaffold-Properties-Search", "Scaffold-Safe-Area", "Scaffold-Edge-to-Edge", "Scaffold-Independent-Edges", "Scaffold-Independent-Off"]
            .into_iter().map(|name|(name.to_string(),LeftTab::Pages,None)).collect();
    }
    if std::env::args().any(|arg|arg=="--opacity-only") {
        cases = ["Opacity-Page", "Opacity-Half", "Opacity-Zero", "Opacity-Widget", "Opacity-Search"]
            .into_iter().map(|name|(name.to_string(),LeftTab::Pages,None)).collect();
    }
    if std::env::args().any(|arg| arg == "--page-overview-only") {
        cases = ["Pages", "Pages-Overview", "Pages-Overview-Filtered", "Pages-Overview-Empty",
            "Pages-Overview-Dark", "Pages-Overview-Long-Names"]
            .into_iter().map(|name| (name.into(), LeftTab::Pages, None)).collect();
    }
    if std::env::args().any(|arg| arg == "--canvas-controls-only") {
        cases = ["Canvas-Controls", "Canvas-Frame-Off", "Canvas-Status-Off", "Canvas-Keyboard-IOS",
            "Canvas-Keyboard-Dark", "Canvas-Keyboard-Android", "Canvas-Keyboard-iPad-Portrait", "Canvas-Keyboard-iPad-Landscape"]
            .into_iter().map(|name| (name.into(), LeftTab::Pages, None)).collect();
    }
    let requested_size = std::env::args().collect::<Vec<_>>().windows(2)
        .find(|args| args[0] == "--audit-size")
        .and_then(|args| args[1].split_once('x').and_then(|(width, height)|
            Some((width.parse::<u32>().ok()?, height.parse::<u32>().ok()?))));
    let sizes = requested_size.map(|size| vec![size]).unwrap_or_else(|| vec![(1100, 700), (1600, 1000)]);
    for (w, h) in sizes {
        for (name, tab, section) in &cases {
            let ctx = Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some(dir.join("unused.png")), false);
            app.screenshot = None;
            app.left = *tab;
            if name.starts_with("Canvas-") {
                app.canvas_frame = name != "Canvas-Frame-Off";
                app.canvas_status_bar = name != "Canvas-Status-Off";
                app.canvas_keyboard = name.contains("Keyboard");
                app.canvas_dark = name.ends_with("Dark");
                if name.ends_with("Android") { app.device = 3; }
                if name.contains("iPad") { app.device = 6; }
                app.landscape = name.ends_with("Landscape");
            }
            if name.starts_with("Pages-Overview") {
                // Synthetic project for checking scroll and clipping; these
                // names and page contents are not attributed to FlutterFlow.
                while app.project.pages.len() < 23 {
                    app.project.pages.push(crate::model::page_from_template("Sign In",
                        &format!("SamplePage{:02}", app.project.pages.len() + 1)));
                }
                app.page_overview.open = true;
                if name.ends_with("Filtered") { app.page_overview.query = "  samplepage1  ".into(); }
                if name.ends_with("Empty") { app.page_overview.query = "MissingPage".into(); }
                if name.ends_with("Dark") { app.canvas_dark = true; }
                if name.ends_with("Long-Names") {
                    app.project.pages[0].name = "A_Page_Name_That_Extends_Beyond_The_Thumbnail_Width".into();
                }
            }
            if name.starts_with("Native-Preview-Zoom-") {
                let zoom = if name.ends_with("Quarter") { 0.25 }
                    else if name.ends_with("Double") { 2.0 } else { 1.0 };
                app.dart_preview.review_zoom(zoom);
            }
            if name.starts_with("Opacity-") {
                app.project = opacity_fixture();
                app.editing = Editing::Page(app.project.pages[1].id);
                app.selected = None;
                if name == "Opacity-Half" { app.project.app_state.iter_mut().find(|v| v.name == "alpha").unwrap().default = "0.5".into(); }
                if name == "Opacity-Zero" { app.project.app_state.iter_mut().find(|v| v.name == "alpha").unwrap().default = "0.0".into(); }
                if name == "Opacity-Widget" { app.editing = Editing::Page(app.project.pages[0].id); app.selected = Some(app.project.pages[0].root.children[1].id); }
                if name == "Opacity-Search" { app.prop_query = "opacity".into(); }
            }
            if name.starts_with("Scaffold-") {
                app.project = scaffold_fixture();
                app.editing = Editing::Page(app.project.pages[0].id);
                app.selected = None;
                if name == "Scaffold-Properties" {
                    let page = &mut app.project.pages[0];
                    page.exclude_background_dismiss_from_accessibility = false;
                    page.disable_android_back_button = false;
                    page.disable_resize_to_avoid_bottom_inset = false;
                }
                if name == "Scaffold-Properties-Search" { app.prop_query = "bottom inset".into(); }
                if name == "Scaffold-Safe-Area" { app.editing = Editing::Page(app.project.pages[1].id); }
                if name == "Scaffold-Edge-to-Edge" { app.editing = Editing::Page(app.project.pages[2].id); }
                if name == "Scaffold-Independent-Edges" { app.project.pages[0].safe_area_edges = Some(crate::model::SafeAreaEdges { left: true, top: false, right: false, bottom: true }); }
                if name == "Scaffold-Independent-Off" { app.project.pages[0].safe_area_edges = Some(crate::model::SafeAreaEdges::all(false)); }
            }
            if name.starts_with("AI-Chat-") {
                app.ai.sel = 1;
                app.ai.checked = true;
                app.ai.status.lock().unwrap()[1].path = Some("codex".into());
                *app.ai.chat.lock().unwrap() = agent_chat_fixture(name == "AI-Chat-Working", name == "AI-Chat-Failed");
                if name == "AI-Chat-Subjects" { *app.ai.chat.lock().unwrap() = agent_chat_subject_fixture(); }
                if name == "AI-Chat-Expanded" { app.ai.expanded_tools.insert(2); }
                if name == "AI-Chat-Working" {
                    *app.ai.running.lock().unwrap() = true;
                    app.ai.started = Some(std::time::Instant::now());
                }
                if name == "AI-Chat-Docked" { app.ai.open = true; }
            }
            if name == "Palette-list" { app.palette_list = true; }
            if name.starts_with("Widget-Tree") {
                ctx.data_mut(|data| data.insert_temp(egui::Id::new("widget_tree_only"), true));
            }
            if name == "Widget-Tree-filtered" {
                ctx.data_mut(|data| data.insert_temp(egui::Id::new("widget_tree_query"), "Text".to_string()));
            }
            if name == "Pages-components" {
                ctx.data_mut(|data| data.insert_temp(egui::Id::new("file_explorer_scope"), 2_usize));
            }
            if name == "Pages-filtered" { app.tree_query = "Home".into(); }
            if name == "Search-results" { app.search_query = "Text".into(); }
            if name.ends_with("no-matches") {
                app.search_query = "UnknownWidget".into();
                if name == "Search-filtered-no-matches" {
                    ctx.data_mut(|data| data.insert_temp(egui::Id::new("project_search_filters"), [true, false, true, true]));
                }
            }
            crate::schema::fill_sample(&mut app.project);
            app.schema.api_open = Some(0);
            app.schema.agent_open = Some(0);
            app.schema.test_sel = Some((0, 0));
            if name == "CloudFunctions-package" { app.schema.cloud_package_open = true; }
            if name == "AppEvents" { app.schema.event_sel = 1; }
            if name == "Agents-empty" { app.project.ai_agents.clear(); }
            if name == "Events-empty" { app.project.app_events.clear(); }
            if name == "Events-short-name" { app.project.app_events[0].name = "a".into(); }
            if name == "Events-consecutive-spaces" { app.project.app_events[0].name = "a  b".into(); }
            if name == "Agents-google" {
                app.project.ai_agents[0].provider = "GOOGLE".into();
                app.project.ai_agents[0].model = crate::schema::provider_models("GOOGLE")[0].into();
            }
            if name == "TestMode-error" {
                app.dart_preview.review_build_error("flutter pub get failed with exit code 69", &["Dependency resolution failed for the review fixture.", "Failed to update packages."]);
            }
            if name == "API-response" { app.schema.api_tab = 2; }
            if name == "API-variables" { app.schema.api_tab = 1; }
            if name == "TestPilot" { app.schema.test_sel = None; }
            if name == "API-advanced" { app.schema.api_tab = 3; }
            if name == "API-group" { app.schema.api_open = None; app.schema.group_open = Some(0); }
            if name == "Events-data" {
                app.project.app_events[0].data_type = app.project.data_types.first().map(|data| data.name.clone()).unwrap_or_else(|| "Unset".into());
                app.project.app_events[0].nullable = false;
            }
            if name == "Storyboard-unconnected" { app.story.show_unconnected = true; }
            if name.starts_with("Storyboard-Connections-") {
                use crate::model::*;
                let mut project = Project::blank("Connections");
                project.pages.extend([Page::new("Destination"), Page::new("OtherSource"), Page::new("OtherDestination"), Page::new("Next")]);
                project.pages[0].on_load = vec![Action::NavigateTo { page: project.pages[1].id }];
                project.pages[2].on_load = vec![Action::NavigateTo { page: project.pages[3].id }];
                project.pages[1].on_load = vec![Action::NavigateTo { page: project.pages[4].id }];
                if name.contains("Overview-Long") {
                    let ids: Vec<_> = project.pages.iter().map(|page| page.id).collect();
                    for (index, id) in ids.into_iter().enumerate() {
                        project.storyboard.insert(id, [index as f32 * 4200.0, 0.0]);
                    }
                }
                app.open_project(project, None);
                app.left = LeftTab::Storyboard;
                app.story.show_nav = !name.ends_with("-Hidden");
                if name.ends_with("-Selected") || name.ends_with("-Focus") {
                    app.story.selected.insert(app.project.initial_page);
                }
                if name.ends_with("-Active-Edge") {
                    app.story.selected.insert(app.project.initial_page);
                    app.story.edge = crate::storyboard::edges(&app.project, true, false).into_iter().next();
                }
                app.story.focus_flow = name.ends_with("-Focus");
            }
            if name == "Storyboard-Crossings" {
                use crate::model::*;
                let mut project = Project::blank("Crossings");
                project.pages.extend([Page::new("Left"), Page::new("Right"),
                    Page::new("Bottom"), Page::new("Top")]);
                let ids: Vec<_> = project.pages.iter().map(|page| page.id).collect();
                project.pages[0].on_load = vec![Action::NavigateTo { page: ids[1] },
                    Action::NavigateTo { page: ids[2] }];
                project.pages[1].on_load = vec![Action::NavigateTo { page: ids[4] }];
                project.pages[2].on_load = vec![Action::NavigateTo { page: ids[3] }];
                app.open_project(project, None);
            }
            if matches!(name.as_str(), "Storyboard-New-Pages" | "Storyboard-Search" | "Storyboard-Hidden-Pages" | "Storyboard-Authentication") {
                app.open_project(crate::model::Project::blank("New Project"), None);
                app.add_page("NewUnconnectedPage", "Blank Page");
                app.add_page("AnotherPage", "Blank Page");
                if name == "Storyboard-Search" { app.story.search = "NewUnconnectedPage".into(); }
                if name == "Storyboard-New-Pages" { app.story.show_unconnected = true; }
                if name == "Storyboard-Authentication" {
                    app.project.settings.insert("auth.enabled".into(), "true".into());
                    app.project.settings.insert("app.logged_in_page".into(), app.project.pages[1].id.to_string());
                }
            }
            if name == "Storyboard-Action-Source" {
                app.story.edge = crate::storyboard::edges(&app.project, true, false).into_iter().find(|edge| edge.anchor.is_some());
            }
            if name == "Storyboard-Components" {
                use crate::model::*;
                let mut root = Node::new(Kind::Column);
                let mut text = Node::new(Kind::Text);
                *text.props.text_mut() = "Actual component content".into();
                root.children.push(text);
                let component = Component { id: new_id(), name: "DetailsSheet".into(), root };
                let mut call = crate::actions::new_call(crate::actions::def("bottom_sheet").unwrap());
                call.params.insert("component".into(), component.id.to_string());
                app.project.pages[0].on_load.push(Action::Do(call));
                app.project.storyboard_components.push(component.id);
                app.project.components.push(component);
                app.story.show_components = true;
            }
            if name == "Storyboard-Connected-Only" { app.story.show_unconnected = false; }
            if name == "Pilot-definition" {
                app.project.test_groups[0].tests[0].entry_page = Some(app.project.pages[0].id);
                app.project.test_groups[0].tests[0].expected_outcome = "The Home page shows the signed-in user.".into();
                app.project.test_groups[0].tests[0].restart_before_test = true;
            }
            if name.starts_with("Provider-") {
                let section_name = section.map(|i| crate::settings::SECTIONS[i].name).unwrap_or("");
                if !name.ends_with("-off") {
                    if let Some(field) = crate::settings::SECTIONS.iter().find(|s| s.name == section_name)
                        .and_then(|s| s.fields.first()).filter(|f| f.key.ends_with(".enabled")) {
                        app.project.settings.insert(field.key.into(), "true".into());
                    }
                }
                if name.ends_with("-production") {
                    app.project.settings.insert("braintree.sandbox".into(), "false".into());
                    app.project.settings.insert("razorpay.production".into(), "true".into());
                }
                if section_name == "SQLite" && ["read", "update", "invalid"].iter().any(|state| name.contains(state)) {
                    app.schema.settings_tabs.insert("SQLite".into(), if name.ends_with("update") { 2 } else { 1 });
                    let draft = crate::provider_pages::SqlDraft { index: None, query: crate::provider_pages::SqlQuery {
                        name: if name.ends_with("invalid") { String::new() } else { "GetNotes".into() },
                        sql: "SELECT * FROM Notes WHERE ID = ${noteId}".into(),
                        variables: vec![vec!["noteId".into(), "Integer".into()]],
                        columns: vec![vec!["Title".into(), "String".into()]],
                    }};
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::provider_pages::SQL_DRAFT), draft));
                }
                if name == "Provider-Algolia-selected" {
                    app.project.collections = ["users", "products"].into_iter().map(|name| crate::model::DataType { name: name.into(), fields: vec![], folder: String::new() }).collect();
                    let entries: Vec<_> = app.project.collections.iter().take(1).map(|c| vec![c.name.clone(), c.name.clone()]).collect();
                    crate::settings::set_rows(&mut app.project, "algolia.indexes", &entries);
                }
                if section_name == "Gemini" && (name.ends_with("-unconfirmed") || name.ends_with("-confirmed")) {
                    app.project.settings.insert("gemini.api_key".into(), "fixture-web-key".into());
                    app.project.settings.insert("gemini.web_key_restricted".into(), name.ends_with("-confirmed").to_string());
                }
                if section_name == "GitHub" {
                    if name.ends_with("-invalid") { app.project.settings.insert("github.repo".into(), "https://github.com/owner/repository/".into()); }
                    if name.ends_with("-git-url") { app.project.settings.insert("github.repo".into(), "https://github.com/owner/repository.git".into()); }
                }
            }
            if name.starts_with("Integration-") {
                let section_name = section.map(|i| crate::settings::SECTIONS[i].name).unwrap_or("");
                if !name.ends_with("-off") {
                    if let Some(field) = crate::settings::SECTIONS.iter().find(|s| s.name == section_name)
                        .and_then(|s| s.fields.first()).filter(|f| f.key.ends_with(".enabled")) {
                        app.project.settings.insert(field.key.into(), "true".into());
                    }
                }
                if name == "Integration-Supabase-oauth" { app.project.settings.remove("supabase.enabled"); }
                if name == "Integration-Firebase-short-id" { app.project.settings.insert("firebase.project_id".into(), "abcde".into()); }
                if name.contains("Supabase-tables") {
                    let schema = serde_json::json!({"definitions":{"profiles":{"properties":{
                        "id":{"type":"integer","format":"int8"}, "name":{"type":"string","format":"text"},
                        "created_at":{"type":"string","format":"timestamptz"},
                        "tags":{"type":"array","items":{"type":"string"}}}}}});
                    crate::project_settings::apply_schema(&mut app.project, &schema).unwrap();
                }
                if name == "Integration-Supabase-tables-clear" { ctx.data_mut(|d| d.insert_temp(egui::Id::new(crate::integration_pages::CLEAR_SCHEMA_DIALOG), true)); }
                if name == "Integration-Setup-fingerprint-error" { crate::settings::set_rows(&mut app.project, "dl.sha256", &[vec!["AB".repeat(32)], vec![vec!["AB"; 20].join(":")]]); }
                if name.ends_with("-create") { ctx.data_mut(|d| d.insert_temp(egui::Id::new("firebase-create-dialog"), true)); }
                if name == "Integration-Links-dialog" { crate::integration_pages::open_link_editor(&ctx); }
            }
            if name.starts_with("General-") {
                app.project.show_nav_bar = name != "General-Bars-off";
                app.project.settings.insert("auth.enabled".into(), "true".into());
                if name.contains("google") { app.project.settings.insert("navbar.style".into(), "Google Nav Bar".into()); }
                if name.contains("floating") { app.project.settings.insert("navbar.style".into(), "Floating Nav Bar".into()); }
                if name.starts_with("General-Tours-") && name != "General-Tours-empty" {
                    let component = crate::model::Component { id: crate::model::new_id(), name: "WelcomeContent".into(), root: crate::model::Node::new(crate::model::Kind::Text).with(|props| { *props.text_mut() = "Explore your app".into(); *props.font_size_mut() = 18.0; }) };
                    let tour = crate::settings_visual::Tour { name: "Welcome Walkthrough".into(), description: "Discover the main features".into(), page: app.project.pages[0].id, steps: vec![crate::settings_visual::TourStep { target: app.project.pages[0].root.children.first().map(|n| n.id).unwrap_or(app.project.pages[0].root.id), content: component.id, placement: "Bottom".into(), ..Default::default() }], ..Default::default() };
                    app.project.components.push(component);
                    if name != "General-Tours-list" {
                        crate::walkthroughs::open(&ctx, tour.clone(), true);
                        ctx.data_mut(|d| {
                            let id = egui::Id::new("walkthrough-editor");
                            let mut draft = d.get_temp::<crate::walkthroughs::Draft>(id).unwrap();
                            if name == "General-Tours-preview" { draft.playing = Some(0); }
                            if name == "General-Tours-pick" { draft.picking = Some((0, Some(tour.steps[0].target))); }
                            if name == "General-Tours-name-error" { draft.tour.name = "Abc".into(); }
                            if name == "General-Tours-duplicate-error" { draft.tour.id = crate::model::new_id(); draft.existing = false; }
                            if name == "General-Tours-target-error" { draft.tour.steps[0].target = app.project.pages[0].root.id; }
                            d.insert_temp(id, draft);
                        });
                    }
                    app.project.settings.insert("walk.tours".into(), serde_json::to_string(&vec![tour]).unwrap());
                }
            }
            if name.starts_with("Deploy-") {
                app.project = crate::model::Project::blank("Project Setup");
                app.editing = Editing::Page(app.project.pages[0].id);
                if matches!(name.as_str(), "Deploy-Env-values" | "Deploy-Env-dialog") {
                    crate::deployment_pages::add_environment(&mut app.project, "Development");
                    crate::deployment_pages::add_environment(&mut app.project, "Staging");
                    app.project.env_values.push(crate::schema::EnvValue { name: "apiUrl".into(), values: vec!["https://api.example.com".into(), "https://dev.example.com".into(), "https://staging.example.com".into()], ..Default::default() });
                }
                if name == "Deploy-Env-dialog" { ctx.data_mut(|d| d.insert_temp(egui::Id::new("new-environment-dialog"), "QA".to_string())); }
                if name.starts_with("Deploy-Auth-") && name != "Deploy-Auth-off" {
                    app.project.settings.insert("auth.enabled".into(), "true".into());
                    app.project.settings.insert("auth.type".into(), match name.as_str() { "Deploy-Auth-custom" => "Custom", "Deploy-Auth-supabase" => "Supabase", _ => "Firebase Auth" }.into());
                    if name == "Deploy-Auth-custom" { app.project.settings.insert("auth.associate_data".into(), "true".into()); }
                }
                if name == "Deploy-Push-on" { app.project.settings.insert("push.enabled".into(), "true".into()); }
                if name == "Deploy-Web-disabled" { app.project.settings.insert("platform.web".into(), "false".into()); }
                if name == "Deploy-Web-restricted-bottom" { crate::deployment_pages::add_environment(&mut app.project, "Staging"); }
                if name == "Deploy-Library-values" { crate::settings::set_rows(&mut app.project, "lib.values", &[vec!["APIKey".into(), "String".into(), String::new(), "true".into()]]); }
                if name == "Deploy-Library-dialog" { ctx.data_mut(|d| d.insert_temp(egui::Id::new("deployment-value-dialog"), ("library".to_string(), None::<usize>, vec!["APIKey".to_string(), "String".into(), String::new(), "true".into()]))); }
            }
            if name.starts_with("Platforms-") || name.starts_with("Permissions-") || name.starts_with("Dependencies-") {
                app.project = crate::model::Project::blank("Project Setup");
                app.editing = Editing::Page(app.project.pages[0].id);
                app.project.settings.insert("perm.Camera".into(), "true".into());
                app.project.settings.insert("perm.Camera.message".into(), "Take a profile photo".into());
                crate::settings::set_rows(&mut app.project, "perm.custom", &[vec!["Custom".into(), "NSSpeechRecognitionUsageDescription".into(), "android.permission.RECORD_AUDIO".into(), "Record a voice note".into()]]);
                crate::settings::set_rows(&mut app.project, "deps.custom", &[vec!["dotted_border".into(), "^2.1.0".into()]]);
                let tab = match name.as_str() { "Dependencies-custom" | "Dependencies-dialog" => 1, "Dependencies-classes" => 2, "Dependencies-packages" => 3, _ => 0 };
                app.schema.settings_tabs.insert("Project Dependencies".into(), tab);
                if name == "Dependencies-dialog" {
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("dependency-dialog"), ("pub".to_string(), None::<usize>, vec!["collection".to_string(), "^1.19.0".into(), String::new()])));
                }
            }
            if name.starts_with("Languages-") {
                app.project = crate::translation_editor::review_project();
                app.editing = Editing::Page(app.project.pages[0].id);
                match name.as_str() {
                    "Languages-empty" => {app.project=crate::model::Project::blank("New Project");app.editing=Editing::Page(app.project.pages[0].id);},
                    "Languages-page" => {app.project.settings.insert("lang.review_open".into(),"WelcomePage".into());},
                    "Languages-permissions" => {
                        app.project.settings.insert("perm.Camera".into(),"true".into());
                        app.project.settings.insert("lang.review_open".into(),"iOS Permission Messages".into());
                    },
                    "Languages-preset" => {app.project.settings.insert("lang.review_open".into(),"Preset In-App Messages".into());},
                    "Languages-picker" => {ctx.data_mut(|d|d.insert_temp(egui::Id::new("language-picker-mode"),"add".to_string()));},
                    "Languages-translate" => {ctx.data_mut(|d|d.insert_temp(egui::Id::new("translate-scope"),"All pages".to_string()));},
                    _ => {},
                }
            }
            if name.starts_with("Responsive-") {
                app.project = crate::responsive::sample_project();
                app.editing = Editing::Page(app.project.pages[0].id);
                app.selected = Some(app.project.pages[0].root.children[1].id);
                app.prop_query = "Visibility".into();
                if name == "Responsive-Tablet" { app.device = 6; }
                if name == "Responsive-Landscape" { app.device = 0; app.landscape = true; app.project.theme.breakpoints.medium = 850.0; }
                if name == "Responsive-Desktop" { app.device = 8; }
                if name == "Responsive-Breakpoints" { app.schema.theme_search = "Breakpoints".into(); }
                if name == "Responsive-All-Hidden" {
                    app.project.pages[0].root.children[1].props.responsive_visibility = crate::responsive::Visibility { mobile: false, tablet: false, tablet_landscape: false, desktop: false };
                }
                if name == "Responsive-Builder-Hidden" {
                    app.project.app_state.push(crate::model::Variable::new("showDetails", crate::model::VarType::Boolean, "true"));
                    app.project.pages[0].root.children[1].props.visible_if = "showDetails".into();
                    app.project.pages[0].root.children[1].props.show_in_builder = false;
                }
            }
            if name.starts_with("Custom-") {
                app.project = crate::custom::sample_project();
                app.editing = Editing::Page(app.project.pages[0].id);
                app.selected = Some(app.project.pages[0].root.children[2].id);
                app.schema.code_sel = 1;
                if name == "Custom-Definition" { app.schema.code_tab = 1; }
                if name == "Custom-UsedBy" { app.schema.code_tab = 2; }
                if name == "Custom-Widget" { app.selected = Some(app.project.pages[0].root.children[1].id); }
                if name == "Custom-Flow" {
                    let mut flow = crate::actions::FlowEditor::new(crate::actions::FlowTarget::Widget(app.selected.unwrap()), crate::model::Trigger::OnTap);
                    flow.sel = Some(crate::actions::Sel { path: vec![], idx: 0 });
                    app.flow_editor = Some(flow);
                }
            }
            if let Some(i) = section {
                app.schema.settings_sel = *i;
                let section = &crate::settings::SECTIONS[*i];
                if let Some(tab) = name.split("-tab").nth(1).and_then(|s| s.split('-').next()).and_then(|s| s.parse::<usize>().ok()) {
                    app.schema.settings_tabs.insert(section.name.into(), tab);
                }
                if name.ends_with("-enabled") { app.project.settings.insert(section.fields[0].key.into(), "true".into()); }
                if std::env::args().any(|a|a=="--project-setup-only") {
                    app.project.settings.insert("supabase.enabled".into(),"true".into());
                    app.project.settings.insert("supabase.url".into(),"https://your-project.supabase.co".into());
                    app.project.settings.insert("supabase.schema".into(),"public".into());
                    app.project.settings.insert("supabase.bucket".into(),"project-media".into());
                    app.project.settings.insert("perm.Camera".into(),"true".into());
                    crate::settings::set_rows(&mut app.project,"perm.custom",&[vec!["Custom access".into(),"NSCustomUsageDescription".into(),"example.permission.CUSTOM".into(),"Allow access to your custom feature.".into(),String::new()]]);
                    crate::settings::set_rows(&mut app.project,"collab.people",&[vec!["designer@example.com".into(),"Editor".into(),"Design review".into()],vec!["reviewer@example.com".into(),"Viewer".into(),String::new()]]);
                    crate::project_settings::create_branch(&mut app.project,"design-review").unwrap();
                    crate::settings::set_rows(&mut app.project,"lang.list",&[vec!["en".into(),"English".into()],vec!["fr".into(),"French".into()]]);
                    app.project.settings.insert("lang.edit_locale".into(),"fr".into());
                    if let Some(source)=crate::localization::sources(&app.project).first() {crate::localization::set_translation(&mut app.project,&source.key,"fr","Traduction du texte".into());}
                    crate::settings::set_rows(&mut app.project,"env.manage",&[vec!["Staging".into(),"Pre-release validation".into()]]);
                    app.project.data_types.push(crate::model::DataType{name:"profiles".into(),folder:"Supabase".into(),fields:vec![crate::model::Variable::new("id",crate::model::VarType::String,""),crate::model::Variable::new("display_name",crate::model::VarType::String,"")]});
                }
                if name.contains("-dynamic") {
                    for key in ["app.platform_names","app.pin_version","app.routing","routing.custom_scheme","routing.override_transition","display.limit_text_scale","auth.enabled"] {app.project.settings.insert(key.into(),"true".into());}
                }
                if name.contains("-loaded") || name.contains("-dark") {
                    let source=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/dock/DockIconLight.png").to_string_lossy().into_owned();
                    app.project.assets.push(source.clone());
                    for key in ["assets.launcher_icon","assets.adaptive_icon","assets.splash_image","assets.splash_dark_image","assets.favicon"] {app.project.settings.insert(key.into(),source.clone());}
                    app.project.settings.insert("assets.splash_dark".into(),"true".into());
                    if name.contains("-dark") {ctx.data_mut(|d|d.insert_temp(egui::Id::new("splash-preview-dark"),true));}
                }
                if name.contains("-filled") && *i==3 {
                    app.project.settings.insert("walk.enabled".into(),"true".into());
                    let pg=&app.project.pages[0];
                    let target=pg.root.children.first().map(|n|n.id).unwrap_or(pg.root.id);
                    let tour=crate::settings_visual::Tour{name:"Discover your app".into(),page:pg.id,steps:vec![crate::settings_visual::TourStep{target,title:"Explore destinations".into(),description:"Find your next adventure here.".into(),..Default::default()},crate::settings_visual::TourStep{target,title:"Save your favorites".into(),shape:"Circle".into(),..Default::default()}],..Default::default()};
                    app.project.settings.insert("walk.tours".into(),serde_json::to_string(&vec![tour]).unwrap());
                }
            }
            if name == "Enums" { app.schema.schema_tab = 1; }
            if name == "Environment" { app.schema.values_tab = 1; }
            if name == "Constants" {
                app.schema.values_tab = 2;
                app.project.constants.push(crate::model::Variable::new("apiVersion", crate::model::VarType::String, "v1"));
            }
            if name == "Theme-Typography" { app.theme_tab = 1; app.schema.theme_search = "Typography".into(); }
            if name == "Theme-Widgets" { app.theme_tab = 2; app.schema.theme_search = "Widget Themes".into(); }
            if name == "Theme-Dark" { app.schema.theme_dark = true; app.canvas_dark = true; }
            if name.starts_with("Parity-") {
                let mut style = crate::theme_widgets::create(&app.project, crate::model::Kind::Button);
                *style.props.radius_mut() = 12.0;
                *style.props.fill_mut() = crate::model::ColorRef::theme("Primary");
                let mut button = crate::model::Node::new(crate::model::Kind::Button).with(|p| *p.text_mut() = "Continue".into());
                crate::theme_widgets::apply(&style, &mut button);
                app.selected = Some(button.id);
                app.project.pages[0].root.children.push(button);
                app.editing = Editing::Page(app.project.pages[0].id);
                crate::theme_widgets::save(&mut app.project, style.clone()).unwrap();
                for (key, data) in [
                    ("theme.spacing", "[[\"Small\",\"8\"],[\"Medium\",\"16\"],[\"Large\",\"24\"]]"),
                    ("theme.radii", "[[\"Small\",\"4\"],[\"Medium\",\"12\"],[\"Pill\",\"100\"]]"),
                    ("theme.shadows", "[[\"Low\",\"2\"],[\"Medium\",\"6\"],[\"High\",\"12\"]]"),
                ] { app.project.settings.insert(key.into(), data.into()); }
                if name.contains("Theme-Widgets") || name.contains("Theme-Editor") {
                    app.theme_tab = 2; app.schema.theme_search = "Widget Themes".into();
                }
                if name.contains("Theme-Editor") { app.schema.theme_editor = Some(style); }
                if name.ends_with("-Dark") { app.schema.theme_preview_dark = true; }
                if name == "Parity-Theme-Tokens" { app.schema.theme_search = "radius".into(); }
                if name.contains("Parameters") {
                    app.schema.pilot_page = 1;
                    if !name.ends_with("Empty") { app.project.test_parameters.push(crate::schema::KeyValue { key: "email".into(), value: "test@example.com".into() }); }
                }
                if name.ends_with("History") { app.schema.pilot_page = 2; }
                if name.ends_with("Legacy") { app.schema.pilot_page = 3; }
                if name == "Parity-Versions" {
                    let fixture = dir.join(format!("version-fixture-{w}-{}.json", crate::model::new_id()));
                    let history = fixture.with_extension("history");
                    if history.exists() { std::fs::remove_dir_all(history)?; }
                    crate::versions::capture(&fixture, &app.project, "Before theme changes", false)?;
                    crate::versions::capture(&fixture, &app.project, "Automatic snapshot", true)?;
                    app.path = Some(fixture);
                    app.versions.open = true;
                }
            }
            if name == "Firestore-filled" { app.project.collections = app.project.data_types.clone(); }
            if name == "CustomCode-filled" { app.project.custom_code.push(Default::default()); }
            if name == "CloudFunctions-filled" || name == "CloudFunctions-configured" {
                let mut source = crate::sources::SourceFile {
                    name: "helloWorld".into(), category: "Cloud Functions".into(), description: "Example callable function".into(),
                    return_type: "String".into(), include_context: false,
                    ..Default::default()
                };
                if name == "CloudFunctions-configured" {
                    source.cloud = crate::sources::CloudSettings { memory: "256MB".into(), timeout_seconds: 90, require_authentication: true, region: "europe-west1".into() };
                }
                source.source = crate::sources::cloud_boilerplate(&source);
                app.project.custom_code.push(source);
            }
            if name == "Media-filled" || name.starts_with("Images-") {
                let fixture_dir = dir.join("fixtures");
                std::fs::create_dir_all(&fixture_dir)?;
                let svg = fixture_dir.join("Color study.svg");
                std::fs::write(&svg, "<svg xmlns='http://www.w3.org/2000/svg' width='640' height='320'><rect width='640' height='320' fill='#47a8a0'/><path d='M0 320L200 60L400 320Z' fill='#155d65'/><circle cx='490' cy='90' r='48' fill='#ffc66e'/><path d='M280 320L480 155L640 320Z' fill='#287b85'/></svg>")?;
                let svg = std::fs::canonicalize(svg)?.to_string_lossy().into_owned();
                app.project.assets = vec![svg.clone()];
                if name == "Media-filled" {
                    let json = fixture_dir.join("configuration.json");
                    std::fs::write(&json, "{\"locale\":\"fr\"}")?;
                    app.project.assets.push(std::fs::canonicalize(json)?.to_string_lossy().into_owned());
                    for (label,w,h) in [("Sunset",320,180),("Portrait",160,240),("Banner",480,120),("Square",240,240),("Landscape",320,200)] {
                        let path=fixture_dir.join(format!("{label}.png"));
                        image::RgbaImage::from_fn(w,h,|x,y| image::Rgba([(255*x/w) as u8,(255*y/h) as u8,150,255])).save(&path)?;
                        app.project.assets.push(std::fs::canonicalize(path)?.to_string_lossy().into_owned());
                    }
                }
                if name.starts_with("Images-") {
                    use crate::model::*;
                    let fit = if name.ends_with("Contain") { ImageFit::Contain } else if name.ends_with("Fill") { ImageFit::Fill } else { ImageFit::Cover };
                    let image = Node::new(Kind::Image).with(|p| { *p.image_path_mut()=svg.clone(); *p.image_fit_mut()=fit; p.width=300.0; p.height=170.0; *p.radius_mut()=24.0; });
                    app.selected = Some(image.id);
                    let circle = Node::new(Kind::CircleImage).with(|p| { *p.image_path_mut()=svg.clone(); *p.image_fit_mut()=fit; p.width=140.0; p.height=140.0; });
                    app.project.pages[0].root = Node::new(Kind::Column).with(|p| {*p.spacing_mut()=24.0;p.padding=[20.0;4];}).kids(vec![image,circle]);
                    app.editing = Editing::Page(app.project.pages[0].id);
                    if name.ends_with("Preview") { app.start_preview(); }
                }
            }
            if name.starts_with("Dashboard") {
                app.view = View::Dashboard;
                app.dashboard.list = name == "Dashboard-List";
                app.dashboard.light = name == "Dashboard-Light";
                if name == "Dashboard-Search" { app.dashboard.query = "travel".into(); }
                if name == "Dashboard-Empty-Search" { app.dashboard.query = "does not exist".into(); }
                if let Some(kind) = name.strip_prefix("Dashboard-Templates-") {
                    app.dashboard.page = crate::dashboard::Page::Templates;
                    app.dashboard.template_kind = match kind { "Pages" => 1, "Components" => 2, _ => 0 };
                    app.dashboard.template_source = 0;
                }
                app.projects = crate::model::PROJECT_TEMPLATES.iter().map(|t| crate::app::ProjectEntry {
                    path: std::path::PathBuf::from(format!("demo-{t}.json")), project: crate::model::project_from_template(t, t),
                }).collect();
            }
            if name.starts_with("Home-AI-") {
                app.view = View::Dashboard;
                app.dashboard.ai_open = true;
                app.ai.checked = true;
                for status in app.ai.status.lock().unwrap().iter_mut() { status.looked = true; }
                app.home_ai.kind = match name.as_str() {
                    "Home-AI-Page" => crate::home_ai::Generation::Page,
                    "Home-AI-Component" => crate::home_ai::Generation::Component,
                    "Home-AI-Content" => crate::home_ai::Generation::Content,
                    _ => crate::home_ai::Generation::App,
                };
                app.home_ai.prompt = app.home_ai.kind.examples()[0].into();
                app.home_ai.setup = name == "Home-AI-Setup" || name == "Home-AI-Sound";
                if name == "Home-AI-Sound" {
                    app.home_ai.settings.insert("ai.chime".into(), "true".into());
                    app.home_ai.settings.insert("ai.chime.name".into(), "Ping".into());
                }
                if name == "Home-AI-Image" { app.home_ai.images.push("reference-screen.png".into()); }
                if name.starts_with("Home-AI-Creating") || name == "Home-AI-Ready" || name == "Home-AI-Failed" {
                    app.home_ai.creation = Some(crate::home_ai_progress::Creation::new(
                        crate::home_ai::Generation::App, "My fitness app".into(),
                        crate::home_ai::Generation::App.examples()[0].into(), vec![]));
                    app.home_ai.creation.as_mut().unwrap().imported = name == "Home-AI-Ready" || name == "Home-AI-Creating-Live";
                    if name == "Home-AI-Creating-Stalled" {
                        *app.ai.activity.lock().unwrap() = Some(std::time::Instant::now() - std::time::Duration::from_secs(50));
                    }
                    *app.ai.running.lock().unwrap() = name.starts_with("Home-AI-Creating");
                    app.ai.started = Some(std::time::Instant::now());
                    app.ai.chat.lock().unwrap().push(crate::ai_builder::Line {
                        tool: None,
                        role: if name == "Home-AI-Failed" { crate::ai_builder::Role::Error } else { crate::ai_builder::Role::Agent },
                        text: if name == "Home-AI-Failed" { "The connection was interrupted. Please reconnect your AI agent and try again." }
                            else if name == "Home-AI-Ready" { "Created your home, workouts and progress pages with connected navigation." }
                            else { "Creating your workout pages and connecting the navigation." }.into(),
                    });
                    app.dashboard.ai_open = false;
                }
                app.projects = crate::model::PROJECT_TEMPLATES.iter().map(|t| crate::app::ProjectEntry {
                    path: std::path::PathBuf::from(format!("demo-{t}.json")), project: crate::model::project_from_template(t, t),
                }).collect();
            }
            if name == "Agent-panel" { app.ai.open = true; }
            if let Some(i) = name.strip_prefix("Preview-").and_then(|s| s.parse::<usize>().ok()) {
                app.editing = Editing::Page(app.project.pages[i].id);
                app.start_preview();
            }
            if let Some(i) = name.strip_prefix("Imported-FlutterFlow-").and_then(|s| s.parse::<usize>().ok()) {
                let archive = std::env::var("FULLAPP_FF_ARCHIVE").ok();
                let files = match &archive {
                    Some(path) => crate::ff_import::read_archive(std::path::Path::new(path)).unwrap_or_default(),
                    None => crate::ff_import::unzip(&crate::project_yaml::zip(&crate::project_yaml::files(&crate::model::project_from_template("Travel App", "Travel App")))).unwrap_or_default(),
                };
                if let Ok((project, _)) = crate::ff_import::project_from_at(&files, archive.as_deref().map(std::path::Path::new)) {
                    let page = project.pages.get(i * project.pages.len().max(1) / 4).map(|p| p.id);
                    // FULLAPP_FF_SHOW names a page or component to open instead.
                    let shown = std::env::var("FULLAPP_FF_SHOW").ok();
                    let named_page = shown.as_ref().and_then(|n| project.pages.iter().find(|p| &p.name == n)).map(|p| p.id);
                    let named_component = shown.as_ref().and_then(|n| project.components.iter().find(|c| &c.name == n)).map(|c| c.id);
                    app.open_project(project, None);
                    // FULLAPP_FF_DEVICE picks the device the original's capture used (e.g. Pixel 9).
                    if let Some(i) = std::env::var("FULLAPP_FF_DEVICE").ok().and_then(|d| crate::screen::DEVICES.iter().position(|x| x.name == d)) { app.device = i; }
                    // FULLAPP_FF_FRAME=off matches captures taken with the device frame hidden.
                    if std::env::var("FULLAPP_FF_FRAME").is_ok_and(|v| v == "off") { app.canvas_frame = false; }
                    // FULLAPP_FF_SAFE=off matches captures taken with the canvas safe area off.
                    if std::env::var("FULLAPP_FF_SAFE").is_ok_and(|v| v == "off") { app.canvas_safe_area = false; }
                    // FULLAPP_FF_TAB=media opens the imported project's Media Assets instead.
                    if std::env::var("FULLAPP_FF_TAB").is_ok_and(|v| v == "media") { app.left = crate::app::LeftTab::Media; }
                    // FULLAPP_FF_TAB=appstate, datatypes, settings, customcode, appevents, apicalls: that panel of the left rail.
                    match std::env::var("FULLAPP_FF_TAB").as_deref() {
                        Ok("appstate") => app.left = crate::app::LeftTab::AppState,
                        Ok("datatypes") => app.left = crate::app::LeftTab::DataTypes,
                        Ok("settings") => app.left = crate::app::LeftTab::Settings,
                        Ok("customcode") => app.left = crate::app::LeftTab::CustomCode,
                        Ok("appevents") => app.left = crate::app::LeftTab::AppEvents,
                        Ok("apicalls") => app.left = crate::app::LeftTab::ApiCalls,
                        _ => {}
                    }
                    // FULLAPP_FF_SETTINGS=<section name> (« Permissions », « App Details »…): that section of the settings.
                    if let Some(i) = std::env::var("FULLAPP_FF_SETTINGS").ok().and_then(|n| crate::settings::SECTIONS.iter().position(|s| s.name == n)) {
                        app.left = crate::app::LeftTab::Settings;
                        app.schema.settings_sel = i;
                    }
                    // FULLAPP_FF_FOLDED=components,CustomCode: those explorer folders folded, as in the capture.
                    if let Ok(names) = std::env::var("FULLAPP_FF_FOLDED") {
                        for name in names.split(',').filter(|n| !n.is_empty()) {
                            ctx.data_mut(|d| d.insert_persisted(egui::Id::new(("explorer_folder", name)), false));
                        }
                    }
                    if let Some(id) = named_component { app.editing = Editing::Component(id); }
                    else if let Some(id) = named_page.or(page) { app.editing = Editing::Page(id); }
                    // The rewrite dialog of the custom code covers the canvas: not in these captures.
                    if std::env::var("FULLAPP_FF_REWRITES").is_err() { app.code_rewrite_notice.clear(); }
                    // FULLAPP_FF_SELECT=<widget name, else kind, then #n>: that widget selected (the n-th of that
                    // name, from 0), and FULLAPP_FF_RIGHT=<Properties|Actions|DynamicChildren|BackendQuery> the right
                    // panel's tab, to capture the panels as the original's (rubriques captures).
                    if let Ok(want) = std::env::var("FULLAPP_FF_SELECT") {
                        let (name, nth) = want.split_once('#').map(|(n, i)| (n.to_string(), i.parse::<usize>().unwrap_or(0))).unwrap_or((want.clone(), 0));
                        let mut found = vec![];
                        // By its name, its kind, or (an instance) its component's name.
                        let project = &app.project;
                        if let Some(root) = app.root() { root.walk(&mut |n| {
                            let component = (n.kind == crate::model::Kind::ComponentRef).then(|| project.component(n.props.component()).map(|c| c.name.clone())).flatten();
                            if n.name == name || n.kind.label() == name || format!("{:?}", n.kind) == name || component.as_deref() == Some(name.as_str())
                                || (n.kind == crate::model::Kind::CustomWidget && *n.props.custom_name() == name) { found.push(n.id) }
                        }); }
                        if let Some(id) = found.get(nth) { app.selected = Some(*id); }
                    }
                    // FULLAPP_FF_FLOW=1: the selected widget's first flow open in the Action Flow Editor (the page's On Page
                    // Load with nothing selected).
                    if std::env::var("FULLAPP_FF_FLOW").is_ok() {
                        let target = match app.selected { Some(id) => crate::actions::FlowTarget::Widget(id), None => match app.editing { Editing::Page(p) => crate::actions::FlowTarget::PageLoad(p), _ => crate::actions::FlowTarget::Widget(0) } };
                        let trigger = app.selected.and_then(|id| app.root().and_then(|r| r.find(id)).and_then(|n| n.flows.first().map(|f| f.trigger))).unwrap_or(crate::model::Trigger::OnTap);
                        app.flow_editor = Some(crate::actions::FlowEditor::new(target, trigger));
                    }
                    if let Ok(tab) = std::env::var("FULLAPP_FF_RIGHT") {
                        app.right = match tab.as_str() { "Actions" => crate::app::RightTab::Actions, "DynamicChildren" => crate::app::RightTab::DynamicChildren,
                            "BackendQuery" => crate::app::RightTab::BackendQuery, "LocalState" => crate::app::RightTab::LocalState, _ => crate::app::RightTab::Properties };
                    }
                    // FULLAPP_WIDGET_TEST=<palette label>: that widget as the palette adds it, alone
                    // in a new blank page (app bar, Column), nothing selected, as the original's
                    // WidgetsTest page shows one dropped widget (rebuild-after/22-widget-captures).
                    if let Ok(label) = std::env::var("FULLAPP_WIDGET_TEST") {
                        use crate::model::*;
                        let kinds: Vec<Kind> = PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
                        if let Some(kind) = kinds.into_iter().find(|k| k.label() == label || format!("{k:?}") == label) {
                            let mut page = Page::new("WidgetsTest");
                            page.app_bar = Some(AppBar { title: "Page Title".into(), ..AppBar::default() });
                            page.root = page.root.kids(vec![Node::new(kind)]);
                            let id = page.id;
                            app.project.pages.push(page);
                            app.editing = Editing::Page(id);
                            app.selected = None;
                        }
                    }
                }
            }
            if name == "Preview-Open-Widgets" {
                use crate::model::*;
                let mut project = Project::blank("Open widgets");
                let field = Node::new(Kind::TextField).with(|p| { *p.label_mut() = "Email".into(); });
                let tip = Node::new(Kind::Tooltip).with(|p| { *p.text_mut() = "Sent to your inbox".into(); p.padding = [8.0; 4]; })
                    .kids(vec![Node::new(Kind::Text).with(|p| *p.text_mut() = "What is this?".into())]);
                let dd = Node::new(Kind::DropDown).with(|p| {
                    *p.options_mut() = vec!["Paris".into(), "Lisbon".into(), "Berlin".into(), "Madrid".into()];
                    *p.hint_mut() = "Cities".into();
                    for (k, v) in [("multi", "true"), ("search", "true"), ("search_hint", "Find a city"), ("focus_border", "#e53935ff"), ("elevation", "8")] { p.spec.insert(k.into(), v.into()); }
                });
                let cal = Node::new(Kind::Calendar).with(|p| { for (k, v) in [("selection", "Date Range"), ("initial", "2026-03-01")] { p.spec.insert(k.into(), v.into()); } });
                let ids = (field.id, tip.id, dd.id, cal.id);
                project.pages[0].root.children = vec![field, tip, dd, cal];
                app.open_project(project, None);
                app.start_preview();
                if let Some(pv) = app.preview.as_mut() {
                    pv.rt.constants.insert(format!("error.{}", ids.0), "Field is required".into());
                    pv.tooltip = Some((ids.1, f64::MAX));
                    pv.menu = Some(ids.2);
                    pv.rt.vals.entry(ids.2).or_default().multi = vec![0, 2];
                    let v = pv.rt.vals.entry(ids.3).or_default();
                    v.sel = Some(10);
                    v.num = Some(14.0);
                }
            }
            if name.starts_with("Editor-") {
                use crate::model::*;
                let mut project = Project::blank("Widget editor");
                project.app_state = vec![Variable::new("buttonCaption", VarType::String, "Continue"),
                    Variable::new("buttonWidth", VarType::Double, "280"), Variable::new("buttonColor", VarType::Color, "#FF4B39EF")];
                project.pages[0].state = vec![Variable::new("pageTitle", VarType::String, "Welcome")];
                project.pages[0].params = vec![Variable::new("label", VarType::String, "Get started")];
                let mut button = Node::new(Kind::Button).with(|p| *p.text_mut() = "Get started".into());
                if name == "Editor-Variables-SampleImage" { button = Node::new(Kind::Image); }
                button.name = "ContinueButton".into();
                let id = button.id;
                if name == "Editor-Bound" {
                    for (key, name) in [("text", "buttonCaption"), ("width", "buttonWidth"), ("fill", "buttonColor")] {
                        button.props.bindings.insert(key.into(), crate::bindings::Binding {
                            ..crate::bindings::Binding::new(crate::bindings::Source::AppState, name)
                        });
                    }
                }
                let mut group = Node::new(Kind::Column).kids(vec![
                    Node::new(Kind::Text).with(|p| { *p.text_mut() = "Welcome".into(); *p.font_size_mut() = 24.0; }), button,
                    Node::new(Kind::Text).with(|p| *p.text_mut() = "Build your next idea".into())]);
                group.name = "Content".into(); *group.props.spacing_mut() = 20.0;
                project.pages[0].root.children = vec![group];
                project.pages[0].root.props.padding = [24.0; 4];
                if name == "Editor-Bound" {
                    let page_id = project.pages[0].id;
                    project.pages[0].root.children[0].children[0].props.bindings.insert("text".into(), crate::bindings::Binding {
                        page: Some(page_id), ..crate::bindings::Binding::new(crate::bindings::Source::PageParameter, "label")
                    });
                    std::fs::write(dir.join("binding-project.json"), crate::model::project_to_json(&project))?;
                }
                if name.starts_with("Editor-Variables-") {
                    let mut input = Node::new(Kind::TextField); input.name = "EmailField".into();
                    project.pages[0].root.children[0].children.push(input);
                    project.design_tokens.push(Variable::new("cardSpacing", VarType::Double, "24"));
                    project.remote_config.push(Variable::new("discount", VarType::Double, "15"));
                    project.settings.insert("firebase.remote_config".into(), "true".into());
                    let mut function = crate::custom::new_file(&project, "Functions");
                    function.name = "calculateTotal".into(); function.return_type = "String".into();
                    function.parameters = vec![crate::custom::Parameter { name: "amount".into(), ty: "double".into(), ..Default::default() }];
                    crate::custom::update_signature(&mut function); project.custom_code.push(function);
                }
                app.open_project(project, None);
                app.left = *tab;
                if *tab == LeftTab::Pages { app.select_canvas_widget(&ctx, id); }
                if name == "Editor-Tree-Locked" {
                    ctx.data_mut(|data| {
                        data.insert_persisted(egui::Id::new("lock_widget_tree_scroll_position"), true);
                        data.remove::<u64>(egui::Id::new("reveal_widget"));
                    });
                }
                if name == "Editor-Tree-Search" {
                    ctx.data_mut(|data| data.insert_temp(egui::Id::new("widget_tree_query"), "ContinueButton".to_string()));
                }
                if name.starts_with("Editor-Variables") { app.prop_query = "Button Text".into(); }
                if name == "Editor-Variables-SampleImage" { app.prop_query = "Image Properties".into(); }
                if name == "Editor-Variables-Double" || name == "Editor-Variables-Remote" { app.prop_query = "width".into(); }
                if name.ends_with("ConditionalBuilder") { app.palette_query = "ConditionalBuilder".into(); }
            }
            if name.starts_with("Object-") { setup_object_inspector(&mut app,name); }
            let mut textures = HashMap::new();
            let mut output = None;
            let mut variable_button = None;
            let mut variable_target = None;
            let mut variable_scroll_point = None;
            // After the audit's own fixtures, so a parity state's setup has the last word.
            if name.starts_with('P') || name.starts_with("R-") || name.starts_with('F') { crate::panel_parity::setup(name, &mut app, &ctx); }
            let mut prev_shapes: Vec<egui::epaint::ClippedShape> = vec![];
            let mut held = None;
            // Multiple frames let egui settle its panels, fonts and scroll areas.
            for frame in 0..120 {
                let scripted = crate::panel_parity::events(name, frame, &prev_shapes, &mut held);
                if name == "Storyboard-Focus" && frame == 60 {
                    let id = app.project.initial_page;
                    crate::storyboard::focus_on(&mut app, id,
                        egui::pos2((56.0 + w as f32 - 8.0) / 2.0, (106.0 + h as f32 - 36.0) / 2.0));
                }
                let scroll_point = if name == "Home-AI-Sound" {
                    ctx.memory(|memory| memory.area_rect(egui::Id::new("home_ai_setup")))
                        .map(|rect| rect.center()).unwrap_or(egui::pos2(w as f32 / 2.0, h as f32 / 2.0))
                } else { egui::pos2(w as f32 - 220.0, h as f32 / 2.0) };
                let out = ctx.run(egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w as f32, h as f32))),
                    time: Some(frame as f64 / 60.0 + if name == "Home-AI-Creating-Later" { 0.8 } else { 0.0 }),
                    events: if !scripted.is_empty() { scripted } else if name.starts_with("Editor-Variables") && (frame == 60 || frame == 61) && variable_button.is_some() {
                        let pos = variable_button.unwrap();
                        vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
                            pos, button: egui::PointerButton::Primary, pressed: frame == 60, modifiers: egui::Modifiers::NONE,
                        }]
                    } else if name.starts_with("Editor-Variables-") && matches!(frame, 75 | 76 | 90 | 91) && variable_target.is_some() {
                        let pos = variable_target.unwrap();
                        vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton { pos, button: egui::PointerButton::Primary,
                            pressed: frame == 75 || frame == 90, modifiers: egui::Modifiers::NONE }]
                    } else if matches!(name.as_str(), "Editor-Variables-Sample" | "Editor-Variables-SampleImage")
                        && matches!(frame, 64 | 80) && variable_target.is_none() && variable_scroll_point.is_some() {
                        vec![egui::Event::PointerMoved(variable_scroll_point.unwrap()),
                            egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -280.0), modifiers: egui::Modifiers::NONE }]
                    } else if matches!(name.as_str(), "Storyboard-Zoom-Max" | "Storyboard-Zoom-Min") && frame == 60 {
                        vec![egui::Event::PointerMoved(egui::pos2(w as f32 / 2.0, h as f32 / 2.0)),
                            egui::Event::Zoom(if name.ends_with("Max") { 100.0 } else { 0.0001 })]
                    } else if (name.ends_with("-bottom") || name == "Home-AI-Sound") && frame > 90 {
                        vec![egui::Event::PointerMoved(scroll_point),
                            egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point,
                                delta: egui::vec2(0.0, -200.0), modifiers: egui::Modifiers::NONE }]
                    } else { vec![] }, ..Default::default()
                }, |ctx| {
                    if name.starts_with("AI-Chat-") && name != "AI-Chat-Docked" {
                        egui::CentralPanel::default().frame(egui::Frame::new().fill(crate::app::BG).inner_margin(egui::Margin::same(8)))
                            .show(ctx, |ui| crate::ai_builder::chat_panel(&mut app, ui));
                    } else { app.draw_ui(ctx); }
                });
                prev_shapes = out.shapes.clone();
                if name.starts_with("Editor-Variables") && frame < 60 {
                    variable_button = app.selected.and_then(|id| ctx.read_response(crate::bindings::button_id(id, if name == "Editor-Variables-SampleImage" { "image_path" } else if name == "Editor-Variables-Double" || name == "Editor-Variables-Remote" { "width" } else { "text" }))).map(|r| r.rect.center());
                }
                if name.starts_with("Editor-Variables-") && ((62..75).contains(&frame) || (78..90).contains(&frame)) {
                    variable_scroll_point = out.shapes.iter().rev().find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.job.text == "Global Properties" && s.clip_rect.contains(t.pos + t.galley.size()/2.0) => Some(t.pos + t.galley.size()/2.0), _ => None,
                    }).or(variable_scroll_point);
                    let labels = match name.as_str() {
                        "Editor-Variables-Responsive" => ["Responsive Value", ""],
                        "Editor-Variables-Conditional" => ["Conditional Value (If/Then/Else)", ""],
                        "Editor-Variables-Inline" => ["Inline Function", ""],
                        "Editor-Variables-Random" => ["Random Data", "Random String"],
                        "Editor-Variables-Function" => ["Custom Functions", "calculateTotal"],
                        "Editor-Variables-Remote" => ["Firebase Remote Config", "discount"],
                        "Editor-Variables-Sample" => ["Sample Data", "Name"],
                        "Editor-Variables-SampleImage" => ["Sample Data", "Image"],
                        "Editor-Variables-Focus" => ["Widget Focus State", "EmailField"],
                        _ => ["", ""],
                    };
                    let label = labels[usize::from(frame >= 78)];
                    variable_target = out.shapes.iter().rev().find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if !label.is_empty() && t.galley.job.text == label && s.clip_rect.contains(t.pos + t.galley.size() / 2.0) => Some(t.pos + t.galley.size() / 2.0), _ => None,
                    });
                }
                for (id, delta) in &out.textures_delta.set {
                    let egui::ImageData::Color(src) = &delta.image;
                    if let Some([x, y]) = delta.pos {
                        let dst: &mut ColorImage = textures.get_mut(id).ok_or("missing texture")?;
                        for row in 0..src.size[1] {
                            let start = (y + row) * dst.size[0] + x;
                            dst.pixels[start..start + src.size[0]].copy_from_slice(&src.pixels[row * src.size[0]..(row + 1) * src.size[0]]);
                        }
                    } else { textures.insert(*id, (**src).clone()); }
                }
                output = Some(out);
            }
            let out = output.unwrap();
            if name.starts_with("R-") {
                // The right panel's texts, top to bottom, for the right-panel parity comparison.
                let mut texts: Vec<(f32, f32, String)> = vec![];
                fn walk(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(f32, f32, String)>) {
                    match shape {
                        egui::Shape::Text(t) if clip.contains(t.pos + t.galley.size() / 2.0) => out.push((t.pos.y, t.pos.x, t.galley.job.text.clone())),
                        egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                        _ => {}
                    }
                }
                for s in &out.shapes { walk(&s.shape, s.clip_rect, &mut texts); }
                texts.retain(|(_, x, t)| *x > w as f32 - 320.0 && !t.trim().is_empty());
                texts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
                let rows: Vec<_> = texts.into_iter().map(|(y, x, t)| serde_json::json!([y, x, t])).collect();
                std::fs::write(dir.join(format!("{name}.json")), serde_json::to_string(&rows)?)?;
            }
            if name.starts_with("Imported-FlutterFlow-") {
                // Where the device screen sits, to crop it beside the original's capture.
                if let Some(r) = ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_capture_rect"))) {
                    std::fs::write(dir.join(format!("{name}-{w}-screen.json")), serde_json::json!([r.min.x, r.min.y, r.max.x, r.max.y]).to_string())?;
                }
            }
            let jobs = ctx.tessellate(out.shapes, out.pixels_per_point);
            let file = format!("{name}-{w}.png");
            rasterize(&jobs, &textures, w, h)?.save(dir.join(&file))?;
            records.push(serde_json::json!({"section":section.map(|i| crate::settings::SECTIONS[i].name),"screen":name,"width":w,"height":h,"image":file,"render":"egui CPU layout review","original_compared":false,
                "native_preview_zoom": if name.starts_with("Native-Preview-Zoom-") { Some(app.dart_preview.page_zoom()) } else { None },
                "storyboard_camera": if *tab == LeftTab::Storyboard { Some(serde_json::json!({"zoom":app.story.zoom,"pan":[app.story.pan.x,app.story.pan.y]})) } else { None }}));
            println!("captured {file}");
        }
    }
    std::fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&records)?)?;
    let cards: String = records.iter().map(|r| format!("<figure><figcaption>{} · {} px</figcaption><a href='{}'><img loading='lazy' src='{}'></a></figure>", format!("{} · {}", r["section"].as_str().unwrap_or(""), r["screen"].as_str().unwrap()),r["width"],r["image"].as_str().unwrap(),r["image"].as_str().unwrap())).collect();
    std::fs::write(dir.join("index.html"), format!("<!doctype html><html lang='fr'><meta charset='utf-8'><link rel='icon' href='data:,'><title>Contrôle des écrans</title><style>body{{background:#101114;color:#eee;font:16px system-ui;margin:24px}}main{{display:grid;grid-template-columns:repeat(auto-fit,minmax(460px,1fr));gap:24px}}figure{{margin:0}}figcaption{{padding:12px}}img{{width:100%;border:1px solid #444}}input{{padding:12px;width:320px}}</style><h1>Contrôle des écrans</h1><p>Rendu hors fenêtre de la reconstruction. Comparaison à l’original non effectuée. Les parcours interactifs et services externes ne sont pas validés par ces images.</p><label>Filtrer <input id='filter' placeholder='Theme, Settings, Preview…'></label><main>{cards}</main><script>document.querySelector('#filter').oninput=e=>document.querySelectorAll('figure').forEach(f=>f.hidden=!f.textContent.toLowerCase().includes(e.target.value.toLowerCase()))</script></html>"))?;
    println!("{} screenshots; original parity remains unverified", records.len());
    Ok(())
}

pub(crate) fn object_project() -> crate::model::Project {
    use crate::{model::*,inspector::*,bindings::{Binding,Source}};
    let mut project=Project::blank("Object Inspector");
    project.collections.push(DataType{name:"products".into(),folder:String::new(),fields:vec![Variable::new("name",VarType::String,""),Variable::new("price",VarType::Double,"0"),Variable::new("active",VarType::Boolean,"true")]});
    project.data_types.push(DataType{name:"products".into(),folder:"Supabase".into(),fields:project.collections[0].fields.clone()});
    project.settings.insert("supabase.enabled".into(),"true".into());
    project.settings.insert("algolia.indexes".into(),serde_json::to_string(&vec![vec!["products"]]).unwrap());
    project.settings.insert("sqlite.read_queries".into(),serde_json::to_string(&vec![crate::provider_pages::SqlQuery{name:"GetProducts".into(),sql:"SELECT * FROM products WHERE price > [minPrice]".into(),variables:vec![vec!["minPrice".into(),"Double".into()]],columns:vec![]}]).unwrap());
    project.api_calls.push(crate::schema::ApiCall{name:"GetProducts".into(),url:"https://example.com/products".into(),variables:vec![crate::schema::ApiVariable{name:"category".into(),default:"Design".into(),..Default::default()}],..Default::default()});
    let mut categories=Variable::new("categories",VarType::String,"[\"Design\",\"Build\",\"Ship\"]");categories.is_list=true;project.app_state.push(categories);
    project.pages[0].state.push(Variable::new("selectedCategory",VarType::String,"Design"));
    let component=Component{id:new_id(),name:"ProductCard".into(),root:Node::new(Kind::Column).kids(vec![Node::new(Kind::Text).with(|p|*p.text_mut()="Product details".into())])};
    project.components.push(component);
    project.components[0].root.inspector.component_parameters.push(Variable::new("title",VarType::String,"Product"));
    project.components[0].root.inspector.component_state.push(Variable::new("expanded",VarType::Boolean,"false"));
    let mut list=Node::new(Kind::Column).kids(vec![Node::new(Kind::Text).with(|p|*p.text_mut()="Category".into())]);
    list.name="CategoryList".into();*list.props.spacing_mut()=16.0;
    let mut value=Binding::new(Source::AppState,"categories");value.ty=Some(VarType::String);
    list.inspector.dynamic=Some(DynamicChildren{variable:"category".into(),value:Some(value),max_items:0});
    let mut item=Binding::new(Source::DynamicItem,"category");item.page=Some(list.id);item.ty=Some(VarType::String);
    list.children[0].props.bindings.insert("text".into(),item);
    project.pages[0].root.children=vec![Node::new(Kind::Text).with(|p|{*p.text_mut()="Explore your categories".into();*p.style_mut()="Headline Medium".into();}),list];
    project.pages[0].root.props.padding=[24.0;4];*project.pages[0].root.props.spacing_mut()=24.0;
    project
}

pub(crate) fn setup_object_inspector(app:&mut FlowApp,name:&str) {
    use crate::{app::RightTab,model::*,inspector::*};
    app.open_project(object_project(),None);app.left=LeftTab::Pages;app.selected=Some(app.project.pages[0].root.children[0].id);
    let kind=if name.contains("Actions-TextField"){Kind::TextField}else if name.contains("Actions-Checkbox"){Kind::Checkbox}else{Kind::Text};
    if kind!=Kind::Text {let mut node=Node::new(kind);node.name="Input".into();let id=node.id;*node.props.label_mut()="Your name".into();app.project.pages[0].root.children.push(node);app.selected=Some(id);}
    if name.contains("Actions-"){app.right=RightTab::Actions;return;}
    if name.contains("Dynamic") {
        app.selected=Some(app.project.pages[0].root.children[1].id);app.right=RightTab::DynamicChildren;
        if !name.ends_with("Configured"){app.selected_node_mut().unwrap().inspector.dynamic=None;}
    } else if name.contains("Backend-") {
        app.selected=Some(app.project.pages[0].root.children[1].id);app.right=RightTab::BackendQuery;
        if !name.ends_with("Empty") {
            let kind=if name.contains("Document"){QueryKind::Document}else if name.contains("API"){QueryKind::Api}else if name.contains("Supabase"){QueryKind::Supabase}else if name.contains("SQLite"){QueryKind::Sqlite}else if name.contains("Algolia"){QueryKind::Algolia}else{QueryKind::Collection};
            let mut query=BackendQuery{kind,source:if matches!(kind,QueryKind::Api|QueryKind::Sqlite){"GetProducts".into()}else{"products".into()},..Default::default()};
            if matches!(kind,QueryKind::Collection|QueryKind::Supabase){query.filters.push(QueryFilter{field:"active".into(),value:crate::bindings::Input::literal(VarType::Boolean,"true"),..Default::default()});query.orders.push(QueryOrder{field:"name".into(),descending:false});}
            if name.contains("Cache"){query.cache.enabled=true;query.cache.name="productCache".into();query.loading.kind="Component".into();query.loading.component=app.project.components[0].id;query.loading.view_in_builder=true;}
            if name.contains("Pagination"){query.infinite_scroll=true;query.page_size=0;query.listen_for_changes=false;}
            app.selected_node_mut().unwrap().inspector.backend=Some(query);
        }
    } else if name.contains("Animations-") {
        app.right=RightTab::Animations;
        let effect=Effect::ALL.into_iter().find(|effect|name.contains(effect.label())).unwrap_or(Effect::Fade);
        let mut animation=new_animation(effect,AnimTrigger::OnPageLoad);
        if name.contains("Quint"){animation.settings.curve="Ease In Out Quint".into();}
        app.selected_node_mut().unwrap().animations.push(animation);
    } else if name.ends_with("Documentation") {
        app.right=RightTab::Documentation;
        let node=app.selected_node_mut().unwrap();node.inspector.documentation="Title of the category chooser. Explains the next step before the user makes a selection.".into();node.inspector.semantic_label="Choose a product category".into();
    } else if name.ends_with("Page-State") {app.selected=None;app.right=RightTab::LocalState;}
    else if name.ends_with("Component-State") || name.ends_with("Component-Parameters") {
        app.editing=Editing::Component(app.project.components[0].id);app.selected=None;
        app.right=if name.ends_with("State"){RightTab::LocalState}else{RightTab::Properties};
    } else if name.ends_with("Component-Instance") {
        let mut node=Node::new(Kind::ComponentRef);*node.props.component_mut()=app.project.components[0].id;
        let id=node.id;app.project.pages[0].root.children.push(node);app.selected=Some(id);
    } else if name.ends_with("Additional") {
        app.prop_query="Additional Flutter Properties".into();app.selected_node_mut().unwrap().inspector.additional_properties="softWrap: false,".into();
    } else {app.prop_query="Text Properties".into();}
}

pub(crate) use fullapp_kit::render::rasterize;

#[cfg(test)]
pub(crate) mod ui_test {
    use super::*;

    #[test]
    fn repeated_page_duplication_keeps_every_exported_page() {
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Pages;
        let original = app.project.initial_page;
        let count = app.project.pages.len();
        for _ in 0..2 {
            app.editing = Editing::Page(original);
            app.selected = None;
            click(&ctx, &mut app, [1600.0, 1000.0], "\u{e09e}");
        }
        assert_eq!(app.project.pages.len(), count + 2);
        let paths: std::collections::HashSet<_> = app.project.pages.iter()
            .map(|page| crate::codegen::page_file(&app.project, page).path).collect();
        assert_eq!(paths.len(), app.project.pages.len(), "Duplicating a page twice overwrites an exported page");
    }

    #[test]
    fn creating_pages_and_components_keeps_generated_names_unique() {
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::Pages;
        app.add_page("Checkout", "Blank Page");
        app.add_page("checkout", "Blank Page");
        app.add_page("Checkout_", "Blank Page");
        for _ in 0..2 {
            app.new_page = Some(crate::app::NewPageDialog { name: "Header".into(), template: 0, component: true, description: String::new(), templates: false, item: None });
            click(&ctx, &mut app, [1600.0, 1000.0], "Create Component");
        }
        let files = crate::codegen::all_files(&app.project);
        let paths: std::collections::HashSet<_> = files.iter().map(|file| file.path.to_lowercase()).collect();
        assert_eq!(paths.len(), files.len(), "Creation must not overwrite a generated file");
        let routes: std::collections::HashSet<_> = app.project.pages.iter().map(|page| &page.route).collect();
        assert_eq!(routes.len(), app.project.pages.len(), "Each page needs a distinct route");
    }

    pub fn frame(ctx: &Context, app: &mut FlowApp, size: [f32; 2], events: Vec<egui::Event>) -> egui::FullOutput {
        ctx.run(egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]))),
            events, ..Default::default()
        }, |ctx| app.draw_ui(ctx))
    }
    pub fn click(ctx: &Context, app: &mut FlowApp, size: [f32; 2], label: &str) {
        for _ in 0..4 { frame(ctx, app, size, vec![]); }
        let output = frame(ctx, app, size, vec![]);
        fn locate(shape: &egui::Shape, label: &str) -> Option<egui::Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == label => Some(t.pos + t.galley.size() / 2.0),
                egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| locate(s, label)),
                _ => None,
            }
        }
        let pos = output.shapes.iter().find_map(|s| locate(&s.shape, label)).or_else(|| canvas_text_at(ctx, app, label)).unwrap_or_else(|| {
            let labels: Vec<_> = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.job.text.as_str()),
                _ => None,
            }).collect();
            panic!("Missing UI control: {label}. Visible labels: {labels:?}")
        });
        assert!(pos.x > 0.0 && pos.x < size[0] && pos.y > 0.0 && pos.y < size[1], "Control outside viewport: {label} at {pos}");
        click_at(ctx, app, size, pos);
    }

    /// The centre of a widget of the canvas (or of the preview) whose text, label or hint is `label`, in the last frame
    /// drawn: the canvas's text is SkParagraph's, painted as textures, not egui text shapes (`canvas_placed`).
    pub fn canvas_text_at(ctx: &Context, app: &FlowApp, label: &str) -> Option<egui::Pos2> {
        if let Some((_, r)) = crate::layout::paint::painted_texts(ctx).into_iter().find(|(t, r)| t == label && r.is_positive()) {
            return Some(r.center());
        }
        let placed: Vec<crate::render::Placed> = ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default();
        let roots = app.project.pages.iter().map(|p| &p.root).chain(app.project.components.iter().map(|c| &c.root));
        let mut ids = vec![];
        for root in roots {
            root.walk(&mut |n: &crate::model::Node| {
                let p = &n.props;
                if p.text() == label || p.label() == label || p.hint() == label {
                    ids.push(n.id);
                }
            });
        }
        placed.iter().filter(|p| ids.contains(&p.id) && p.rect.is_positive()).max_by_key(|p| p.depth).map(|p| p.rect.center())
    }

    /// One character typed in the focused field.
    pub fn type_char(ctx: &Context, app: &mut FlowApp, size: [f32; 2], c: char) {
        frame(ctx, app, size, vec![egui::Event::Text(c.to_string())]);
    }

    pub fn click_at(ctx: &Context, app: &mut FlowApp, size: [f32; 2], pos: egui::Pos2) {
        frame(ctx, app, size, vec![egui::Event::PointerMoved(pos), egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed: true, modifiers: egui::Modifiers::NONE,
        }]);
        frame(ctx, app, size, vec![egui::Event::PointerButton {
            pos, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE,
        }]);
    }

    #[test]
    fn left_page_controls_create_and_configure_real_project_data() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.left = LeftTab::Firestore;
            app.project.collections.clear();
            // "+" opens Create Collection; the gear opens Firestore Settings (panels/06-firestore).
            click(&ctx, &mut app, size, "+");
            frame(&ctx, &mut app, size, vec![egui::Event::Text("users".into())]);
            click(&ctx, &mut app, size, "Create");
            assert_eq!(app.project.collections.len(), 1);
            click(&ctx, &mut app, size, "\u{f36e}");
            click(&ctx, &mut app, size, "Open Firebase settings");
            assert_eq!(app.left, LeftTab::Settings);
            assert_eq!(crate::settings::SECTIONS[app.schema.settings_sel].name, "Firebase");
            app.left = LeftTab::AppState;
            let before = app.project.app_state.len();
            click(&ctx, &mut app, size, "+ Add Variable");
            assert_eq!(app.project.app_state.len(), before + 1);

            app.left = LeftTab::ApiCalls;
            click(&ctx, &mut app, size, "+");
            click(&ctx, &mut app, size, "Create API Call");
            assert!(app.project.api_calls.last().unwrap().url.is_empty());
            click(&ctx, &mut app, size, "Advanced Settings");
            assert_eq!(app.schema.api_tab, 3);

            app.left = LeftTab::AppEvents;
            app.project.app_events = vec![crate::schema::AppEvent { name: "Cart Updated".into(), ..Default::default() }];
            app.project.data_types = vec![crate::model::DataType { name: "Cart".into(), fields: vec![], folder: String::new() }];
            click(&ctx, &mut app, size, "Include event data");
            assert_eq!(app.project.app_events[0].data_type, "Cart");
            click(&ctx, &mut app, size, "Nullable");
            assert!(!app.project.app_events[0].nullable);

            app.left = LeftTab::AiAgents;
            app.project.ai_agents.clear();
            click(&ctx, &mut app, size, "Create agent");
            assert_eq!(app.project.ai_agents.len(), 1);
            click(&ctx, &mut app, size, "Google");
            assert_eq!(app.project.ai_agents[0].provider, "GOOGLE");
            app.project.ai_agents[0].audio = true;
            app.project.ai_agents[0].video = true;
            app.project.ai_agents[0].pdf = true;
            click(&ctx, &mut app, size, "OpenAI");
            let agent = &app.project.ai_agents[0];
            assert!(!agent.audio && !agent.video && !agent.pdf);
        }
    }

    #[test]
    fn schema_table_edits_all_supported_types_and_duplicates_fields() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            app.left = LeftTab::DataTypes;
            app.project.data_types = vec![crate::model::DataType {
                name: "Record".into(),
                fields: vec![crate::model::Variable::new("value", crate::model::VarType::String, "")],
                folder: String::new(),
            }];
            click(&ctx, &mut app, size, "\u{f00d}");
            for _ in 0..4 { frame(&ctx, &mut app, size, vec![]); }
            let output = frame(&ctx, &mut app, size, vec![]);
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "Edit Field")), "Pencil must open the field form");
            let combo = output.shapes.iter().filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text == "String" => Some(text.pos + text.galley.size() / 2.0),
                _ => None,
            }).last().expect("Field type selector must be visible in the popup");
            for pressed in [true, false] {
                frame(&ctx, &mut app, size, vec![egui::Event::PointerMoved(combo), egui::Event::PointerButton {
                    pos: combo, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE,
                }]);
            }
            click(&ctx, &mut app, size, "Color");
            click(&ctx, &mut app, size, "Is List");
            click(&ctx, &mut app, size, "Done");
            assert_eq!(app.project.data_types[0].fields[0].ty, crate::model::VarType::Color);
            assert!(app.project.data_types[0].fields[0].is_list);
            click(&ctx, &mut app, size, "\u{ef7f}");
            let fields = &app.project.data_types[0].fields;
            assert_eq!(fields.len(), 2);
            assert_ne!(fields[0].name, fields[1].name);
            assert_eq!(fields[1].ty, crate::model::VarType::Color);
        }
    }

    #[test]
    fn test_mode_error_buttons_use_the_actual_failure() {
        let ctx = Context::default();
        let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
        app.screenshot = None;
        app.left = LeftTab::TestMode;
        app.ai.checked = true;
        app.dart_preview.review_build_error("flutter pub get failed", &["Dependency conflict in the test fixture"]);
        click(&ctx, &mut app, [1100.0, 700.0], "✧ Fix with AI");
        assert!(app.ai.open);
        assert!(app.ai.prompt.contains("flutter pub get failed"));
        assert!(app.ai.prompt.contains("Dependency conflict in the test fixture"));
        app.ai.open = false;
        click(&ctx, &mut app, [1100.0, 700.0], "⊗ End session");
        let output = frame(&ctx, &mut app, [1100.0, 700.0], vec![]);
        assert!(!output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.job.text == "Error Getting Packages")));
    }

    #[test]
    fn test_pilot_fields_and_cloud_boilerplate_survive_normal_ui_changes() {
        for size in [[1100.0, 700.0], [1600.0, 1000.0]] {
            let ctx = Context::default();
            let mut app = FlowApp::new_with_context(&ctx, Some("unused.png".into()), false);
            app.screenshot = None;
            crate::schema::fill_sample(&mut app.project);
            app.left = LeftTab::TestPilot;
            app.schema.test_sel = Some((0, 0));
            click(&ctx, &mut app, size, "Advanced Settings");
            click(&ctx, &mut app, size, "Restart before test");
            assert!(app.project.test_groups[0].tests[0].restart_before_test);
            click(&ctx, &mut app, size, "App default");
            let page = app.project.pages.last().unwrap();
            let name = page.name.clone();
            let page_id = page.id;
            click(&ctx, &mut app, size, &name);
            assert_eq!(app.project.test_groups[0].tests[0].entry_page, Some(page_id));

            app.left = LeftTab::CloudFunctions;
            let source = crate::custom::new_file(&app.project, "Cloud Functions");
            app.project.custom_code.push(source);
            app.schema.code_sel = app.project.custom_code.len() - 1;
            let index = app.schema.code_sel;
            app.project.custom_code[index].cloud.require_authentication = true;
            click(&ctx, &mut app, size, "Copy to Editor");
            assert!(app.project.custom_code[index].source.contains("!context.auth.uid"));
            assert!(!app.project.custom_code[index].source.contains("runWith"));
        }
    }
}
