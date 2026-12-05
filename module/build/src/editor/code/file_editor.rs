pub use fullapp_build_core::editor::code::file_editor::*;
use crate::{studio::*, core::model::Project};
use egui::{RichText, Ui};
use fullapp_i18n::t;
use fullapp_theme::{color, Role};
use crate::editor::tone::ff;
use crate::editor::code::check::Checker;
use crate::run::dart_preview::DartPreview;
use crate::editor::Editor;
use crate::run::localrun::LocalRun;
use crate::editor::data::schema::SchemaUi;
use crate::core::project_setting::file_explorer::CONFIGURATION;
pub fn active(editor: &Editor) -> bool { editor.left == LeftTab::Pages && editor.file_editor.path.is_some() }
pub fn open(schema: &mut SchemaUi, editor: &mut Editor, path: &str) {
    if let Some(index) = editor.project.custom_code.iter().position(|f| crate::editor::data::sources::source_path(f) == path) {
        schema.code_sel = index;
        schema.code_tab = 0;
        schema.code_return = None;
    } else if FILES.iter().any(|f| f.2 == path) {
        let settings = configuration(&editor.project).files.get(path).cloned().unwrap_or_default();
        let draft=editor.file_editor.drafts.entry(path.into()).or_insert(Draft { baseline:settings.clone(), settings:settings.clone() });
        if draft.settings==draft.baseline {draft.settings=settings.clone();draft.baseline=settings;}
    } else { return; }
    editor.file_editor.path = Some(path.into());
    editor.left = LeftTab::Pages;
}
pub fn open_at(schema: &mut SchemaUi, editor: &mut Editor, path: &str, line: usize) -> bool {
    if !editor.project.custom_code.iter().any(|f| crate::editor::data::sources::source_path(f) == path) {
        return false;
    }
    open(schema, editor, path);
    editor.file_editor.goto_line = Some((path.to_string(), line.max(1)));
    true
}
pub fn close(editor: &mut Editor) { editor.file_editor.path = None; editor.file_editor.lock_confirmation = None; }

pub fn audit_state(app: &mut FlowApp, name: &str) {
    let Some(path) = app.file_editor.path.clone() else { return };
    let dialog = |app: &mut FlowApp, kind: &str| app.file_editor.dialog = Some((path.clone(), kind.into(), String::new(), String::new()));
    let new_variable = |app: &mut FlowApp| if let Some(d) = app.file_editor.drafts.get_mut(&path) { d.settings.variables.push(FileVariable { name: String::new(), ty: "String".into(), value: String::new() }); };
    match name.split_once('-').map(|(_, rest)| rest).unwrap_or("") {
        "main-initial" => app.file_editor.open_picker = Some(true),
        "main-final" => app.file_editor.open_picker = Some(false),
        "main-variable" | "manifest-variable" => new_variable(app),
        "main-setvariable" => { new_variable(app); app.file_editor.open_variable_picker = Some(0); }
        "main-discard" => { new_variable(app); app.file_editor.discard_prompt = true; }
        "manifest-activity" => dialog(app, "activity"),
        "manifest-application" => dialog(app, "application"),
        "manifest-component" => dialog(app, "component"),
        "proguard-rule" => dialog(app, "rule"),
        "gradle-dependency" => dialog(app, "dependency"),
        "gradle-plugin" => dialog(app, "plugin"),
        "gradle-repository" => dialog(app, "repository"),
        "plist-property" => dialog(app, "property"),
        "entitlements-entitlement" => dialog(app, "entitlement"),
        "appdelegate-import" => dialog(app, "import"),
        "appdelegate-snippet" => dialog(app, "snippet"),
        _ => {}
    }
}

pub fn uses_action_in_editor(editor: &Editor, name: &str) -> bool {
    uses_action(&editor.project, name) || editor.file_editor.drafts.get(MAIN).is_some_and(|draft|
        draft.settings.initial_actions.iter().chain(&draft.settings.final_actions).any(|n| n == name))
}

pub(crate) fn references_tip() -> String {
    format!("{}\n\n{}\n\n{}", t!("build-code-references-tip"), t!("build-code-references-tip-highlight"), t!("build-code-references-tip-loading"))
}

fn heading(ui: &mut Ui, id: &str, title: &str, tip: &str) -> egui::Response {
    ui.add_space(20.0);
    ui.horizontal(|ui| {
        let (text, surface, border) = (color(ui, Role::FormText), color(ui, Role::FormSurface), color(ui, Role::BuildCodeBorder));
        ui.label(RichText::new(title).family(egui::FontFamily::Name("storyboard-bold".into())).color(text).size(12.5));
        let response=ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
            ui.add_sized([26.0,26.0],egui::Button::new(RichText::new("+").size(15.0).color(text))
                .fill(surface).stroke(egui::Stroke::new(1.0,border)).corner_radius(6)).on_hover_text(tip)
        }).inner;
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_heading",id)),response.rect));
        response
    }).inner
}

fn action_settings(ui: &mut Ui, project: &Project, names: &mut Vec<String>, initial: bool, query: &mut String, open: bool) {
    let title=if initial {"Initial actions"} else {"Final actions"};
    let shown_title=if initial {t!("build-code-initial-actions")} else {t!("build-code-final-actions")};
    let add=heading(ui,title,&shown_title,&t!("build-code-add-custom-action"));
    if add.clicked() || open { query.clear(); }
    let popup_id=egui::Popup::default_response_id(&add);
    if open { egui::Popup::open_id(ui.ctx(), popup_id); }
    egui::Popup::menu(&add).align(egui::RectAlign::LEFT_START).gap(12.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(290.0);
        ui.set_max_width(290.0);
        ui.set_min_height(450.0);
        let (text, muted, soft) = (color(ui, Role::FormText), color(ui, Role::BuildCodeMuted), color(ui, Role::TextMuted));
        ui.horizontal(|ui| {
            ui.label(RichText::new(t!("build-code-choose-custom-action")).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).on_hover_text(t!("close")).clicked() { ui.close(); }
            });
        });
        let search=ui.add(egui::TextEdit::singleline(query).hint_text(t!("build-code-search-custom-actions")).desired_width(270.0));
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new(("search_box_rect","Search custom actions...")),search.rect));
        let available=crate::editor::left::palette_search::action_items(
            project.custom_code.iter().filter(|f|eligible_action(project,&f.name)&&!names.contains(&f.name)),
            |file|file.name.as_str(),query);
        if available.is_empty() {
            ui.label(t!("build-code-no-matching-actions"));
            ui.label(RichText::new(t!("build-code-create-one-from-add")).size(12.0).color(soft));
        }
        let mut visible=Vec::new();
        egui::ScrollArea::vertical().max_height(240.0).show(ui,|ui| {
            for file in available {
                let choice=ui.button(&file.name);
                if ui.clip_rect().contains(choice.rect.center()) { visible.push(file.name.clone()); }
                if choice.clicked() {names.push(file.name.clone());ui.close();break;}
            }
        });
        info_box(ui, &t!("build-code-only-actions-without-arguments-are-listed"));
        ui.label(RichText::new(t!("build-code-build-context-counts-as-arguments")).size(12.0).color(soft));
        ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("file_action_picker"),(popup_id,initial,query.clone(),visible)));
    });
    let (muted, text, red) = (color(ui, Role::BuildCodeMuted), color(ui, Role::Text), color(ui, Role::BuildEditorRed));
    if names.is_empty() {ui.label(RichText::new(t!("build-code-no-actions")).color(muted).size(12.0));}
    let mut remove=None;let mut reorder=None;
    for (i,name) in names.iter().enumerate() {
        ui.push_id((title,i),|ui|ui.horizontal(|ui| {
            ui.label(RichText::new(name).color(if eligible_action(project,name) {text}else{red}));
            if ui.small_button("×").on_hover_text(t!("build-code-remove-action")).clicked(){remove=Some(i);}
            if ui.add_enabled(i>0,egui::Button::new("↑").small()).clicked(){reorder=Some((i,i-1));}
            if ui.add_enabled(i+1<names.len(),egui::Button::new("↓").small()).clicked(){reorder=Some((i,i+2));}
        }));
    }
    if let Some(i)=remove {names.remove(i);} if let Some((a,b))=reorder {reorder_action(names,a,b);}
    ui.add(egui::Label::new(RichText::new(if initial {t!("build-code-run-at-the-start-of-main")}else{t!("build-code-run-at-the-end-of-main")}).color(muted).size(12.0)).wrap());
}
fn info_box(ui: &mut Ui, text: &str) {
    let [fill, edge, icon, ink] = fullapp_theme::colors(ui, [Role::BuildCodeInfoFill, Role::BuildCodeInfoEdge, Role::BuildCodeInfoIcon, Role::FormText]);
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0,edge)).corner_radius(8).inner_margin(12).show(ui,|ui|{
        ui.horizontal_top(|ui|{
            ui.label(RichText::new(crate::render::icon_glyph("info_outline").to_string()).family(egui::FontFamily::Name("material".into())).size(16.0).color(icon));
            ui.add(egui::Label::new(RichText::new(text).size(13.0).color(ink)).wrap());
        });
    });
}

fn trash(ui: &mut Ui, tip: &str) -> egui::Response {
    let muted = color(ui, Role::BuildCodeMuted);
    ui.add(egui::Button::new(RichText::new("\u{e18e}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).on_hover_text(tip)
}

fn settings_ui(ui: &mut Ui, project: &Project, path: &str, settings: &mut FileSettings, state: &mut EditorState) {
    let (text, muted) = (color(ui, Role::FormText), color(ui, Role::BuildCodeMuted));
    ui.label(RichText::new(t!("build-code-file-settings")).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(text));
    ui.add_space(8.0);
    let open_picker = state.open_picker.take();
    if path==MAIN && !settings.unlocked {
        ui.add(egui::Label::new(RichText::new(t!("build-code-organize-main-actions")).size(12.0).color(muted)).wrap());
        ui.add_space(8.0);
        info_box(ui, &t!("build-code-only-actions-without-arguments-can-be-added"));
        ui.add(egui::Label::new(RichText::new(t!("build-code-build-context-counts-as-arguments")).size(12.0).color(muted)).wrap());
        action_settings(ui,project,&mut settings.initial_actions,true,&mut state.action_search[0],open_picker==Some(true));
        action_settings(ui,project,&mut settings.final_actions,false,&mut state.action_search[1],open_picker==Some(false));
        ui.add_space(14.0);ui.separator();
    } else if path!=MAIN {
        let description=match path.rsplit('/').next().unwrap_or(path) {
            "AndroidManifest.xml"=>t!("build-code-describe-android-manifest"),
            "Info.plist"=>t!("build-code-describe-info-plist"),
            "Runner.entitlements"=>t!("build-code-describe-entitlements"),
            "proguard-rules.pro"=>t!("build-code-describe-proguard"),
            "build.gradle"=>t!("build-code-describe-gradle"),
            "AppDelegate.swift"=>t!("build-code-describe-app-delegate"),
            "MainActivity.kt"=>t!("build-code-describe-main-activity"),
            "Podfile"=>t!("build-code-describe-podfile"),
            _=>String::new(),
        };
        ui.add(egui::Label::new(RichText::new(description).color(muted).size(12.0)).wrap());
        for section in sections(path) {
            if heading(ui, section.title, &ff(section.title), &ff(section.dialog)).clicked() {
                state.dialog = Some((path.into(), section.kind.into(), String::new(), String::new()));
            }
            let mut remove = None;
            let mut edit = None;
            let mut any = false;
            for (i, entry) in settings.entries.iter().enumerate().filter(|(_, e)| e.kind == section.kind) {
                any = true;
                ui.push_id(("entry", i), |ui| ui.horizontal(|ui| {
                    let shown = if entry.name.trim().is_empty() { entry.value.lines().next().unwrap_or("").trim().to_string() } else { entry.name.clone() };
                    ui.add(egui::Label::new(RichText::new(shown).color(text).size(13.0)).truncate());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if trash(ui, &t!("delete")).clicked() { remove = Some(i); }
                        if ui.add(egui::Button::new(RichText::new("\u{e1f9}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).on_hover_text(t!("edit")).clicked() { edit = Some(i); }
                    });
                }));
            }
            if let Some(i) = edit { let e = &settings.entries[i]; state.dialog = Some((path.into(), format!("{}#{i}", e.kind), e.name.clone(), e.value.clone())); }
            if let Some(i) = remove { settings.entries.remove(i); }
            if !any { ui.label(RichText::new(ff(section.empty)).color(muted).size(12.0)); }
            ui.add(egui::Label::new(RichText::new(ff(section.help)).color(muted).size(12.0)).wrap());
            ui.add_space(13.0);
        }
        let mut remove = None;
        for (i, entry) in settings.entries.iter_mut().enumerate().filter(|(_, e)| !sections(path).iter().any(|s| s.kind == e.kind)) {
            ui.push_id(("legacy", i), |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} · {}", entry.kind, entry.name)).color(muted).size(12.0));
                if trash(ui, &t!("delete")).clicked() { remove = Some(i); }
            }));
        }
        if let Some(i) = remove { settings.entries.remove(i); }
        if !sections(path).is_empty() { ui.add_space(6.0); ui.separator(); }
    }
    let salt = "Variables";
    if heading(ui,salt,&t!("build-code-variables"),&t!("build-code-add-variable")).clicked(){
        settings.variables.push(FileVariable{name:String::new(),ty:"String".into(),value:String::new()});
    }
    if settings.variables.is_empty(){
        ui.label(RichText::new(t!("build-code-no-variables")).size(12.0).color(muted));
        ui.add(egui::Label::new(RichText::new(t!("build-code-add-variables-to-customize")).size(12.0).color(muted)).wrap());
    }
    let open_variable = state.open_variable_picker.take();
    let choices: Vec<(String, &'static str, crate::core::model::VarType)> = project.constants.iter().map(|c| (c.name.clone(), "Constant", c.ty))
        .chain(project.env_values.iter().filter(|e| !e.private).map(|e| (e.name.clone(), "Environment", e.ty))).collect();
    let mut remove=None;
    for (i,v) in settings.variables.iter_mut().enumerate(){ui.push_id(("file_variable",i),|ui|{
        let fold_id = ui.make_persistent_id("folded");
        let mut folded = ui.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(false);
        let border = color(ui, Role::BuildCodeBorder);
        egui::Frame::new().stroke(egui::Stroke::new(1.0,border)).corner_radius(8).show(ui,|ui|{
            ui.set_width(ui.available_width());
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                    ui.label(RichText::new(if v.name.is_empty() {t!("build-code-new-variable")} else {v.name.clone()}).color(text).size(13.0));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        let chevron = if folded {"\u{e06f}"} else {"\u{e06d}"};
                        if ui.add(egui::Button::new(RichText::new(chevron).family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).clicked() { folded = !folded; }
                        if trash(ui, &t!("build-code-delete-variable")).clicked(){remove=Some(i);}
                    });
                });
            });
            if folded { return; }
            ui.separator();
            egui::Frame::new().inner_margin(12).show(ui,|ui|{
                ui.label(RichText::new(t!("build-code-name")).size(12.5).color(muted));
                ui.add_sized([ui.available_width(),30.0],egui::TextEdit::singleline(&mut v.name).id(egui::Id::new(("file_variable_name",path,i))).vertical_align(egui::Align::Center));
                ui.add_space(4.0);
                let gear = ui.horizontal(|ui|{
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.label(RichText::new(t!("build-code-value")).size(12.5).color(muted));
                    let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 21.0), egui::Sense::click());
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "\u{e986}", egui::FontId::new(15.0, egui::FontFamily::Name("flutterflow-icons".into())), color(ui, Role::Variable));
                    response.on_hover_text(t!("build-code-set-from-variable"))
                }).inner;
                let bound = matches!(v.ty.as_str(), "Constant" | "Environment");
                if bound {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::hover());
                    ui.painter().rect_stroke(rect, 8, egui::Stroke::new(1.0, border), egui::StrokeKind::Inside);
                    let constant = v.ty == "Constant";
                    ui.painter().text(rect.left_center() + egui::vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, format!("{} · {}", if constant {t!("build-code-constants")} else {t!("build-code-environment-values")}, v.value), egui::FontId::proportional(13.0), color(ui, Role::AccentHover));
                    let x = egui::Rect::from_min_size(egui::pos2(rect.right() - 26.0, rect.top() + 4.0), egui::vec2(22.0, 22.0));
                    ui.painter().text(x.center(), egui::Align2::CENTER_CENTER, "\u{e1b2}", egui::FontId::new(12.0, egui::FontFamily::Name("lucide-light".into())), muted);
                    if ui.interact(x, ui.make_persistent_id("unbind"), egui::Sense::click()).on_hover_text(t!("build-code-remove-variable")).clicked() { v.ty = "String".into(); v.value.clear(); }
                } else {
                    ui.add_sized([ui.available_width(),30.0],egui::TextEdit::singleline(&mut v.value).id(egui::Id::new(("file_variable_value",path,i))).hint_text(t!("build-code-unset")).vertical_align(egui::Align::Center));
                }
                let popup_id = egui::Popup::default_response_id(&gear);
                if open_variable == Some(i) { egui::Popup::open_id(ui.ctx(), popup_id); }
                egui::Popup::menu(&gear).align(egui::RectAlign::LEFT_START).gap(75.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui|{
                    ui.set_min_width(290.0);
                    ui.set_max_width(290.0);
                    ui.set_min_height(400.0);
                    let query_id = ui.make_persistent_id("variable_query");
                    let mut query: String = ui.data(|d| d.get_temp(query_id)).unwrap_or_default();
                    let (text, muted) = (color(ui, Role::FormText), color(ui, Role::BuildCodeMuted));
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(t!("build-code-set-variable")).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(text));
                            ui.label(RichText::new(t!("build-code-type-string")).size(12.0).color(muted));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).clicked() { ui.close(); }
                        });
                    });
                    ui.add(egui::TextEdit::singleline(&mut query).hint_text(t!("build-code-search-variables")).desired_width(276.0));
                    ui.data_mut(|d| d.insert_temp(query_id, query.clone()));
                    ui.separator();
                    ui.label(RichText::new(t!("build-code-source-heading")).size(11.5).strong().color(muted));
                    let q = query.to_lowercase();
                    let shown: Vec<_> = choices.iter().filter(|(n, _, _)| n.to_lowercase().contains(&q)).collect();
                    if shown.is_empty() { ui.label(RichText::new(t!("build-code-no-variables-available")).size(12.5).color(text)); }
                    for (name, source, ty) in shown {
                        let choice = format!("{name}  ·  {}  ·  {}", if *source == "Constant" {t!("build-code-constants")} else {t!("build-code-environment-values")}, ff(ty.label()));
                        if ui.add(egui::Button::selectable(false, RichText::new(choice)).truncate()).clicked() {
                            v.ty = (*source).into(); v.value = name.clone(); ui.close();
                        }
                    }
                });
            });
        });
        ui.data_mut(|d| d.insert_temp(fold_id, folded));
        ui.add_space(6.0);
    });}
    if let Some(i)=remove{settings.variables.remove(i);}
}

pub(crate) fn source_highlight(on: &egui::Visuals, source: &str) -> egui::text::LayoutJob {
    let mut job=crate::studio::dialogs::highlight_editable(source);
    let keyword=crate::studio::dialogs::highlight_editable("class").sections.first().map(|section|section.format.color);
    let [string, comment, word, plain] = fullapp_theme::colors(on, [Role::BuildCodeSyntaxString, Role::BuildCodeSyntaxComment, Role::BuildCodeSyntaxKeyword, Role::BuildCodeSyntaxPlain]);
    for section in &mut job.sections {
        let token=&source[section.byte_range.clone()];
        section.format.color=if token.starts_with(['\'', '"']) {
            string
        } else if token.trim_start().starts_with("//") {
            comment
        } else if Some(section.format.color)==keyword {
            word
        } else {
            plain
        };
        section.format.font_id=egui::FontId::monospace(12.0);
        section.format.line_height=Some(18.0);
    }
    job
}

fn save_draft(editor: &mut Editor, path: &str, draft: &mut Draft) -> bool {
    let previous = CONFIGURATION.raw(&editor.project).cloned();
    let previous_updated = editor.project.updated;
    let mut configuration = configuration(&editor.project);
    configuration.files.insert(path.into(), draft.settings.clone());
    store(editor.project.scope(), &configuration);
    if editor.save() {
        draft.baseline = draft.settings.clone();
        editor.toast(t!("build-code-file-settings-updated"));
        true
    } else {
        if let Some(previous) = previous {
            CONFIGURATION.set(editor.project.scope(), previous);
        } else {
            CONFIGURATION.clear(editor.project.scope());
        }
        editor.project.scope().updated = previous_updated;
        false
    }
}

pub fn workspace(local: &mut LocalRun, schema: &mut SchemaUi, dart_preview: &mut DartPreview, code_check: &mut Checker, editor: &mut Editor, ui: &mut Ui) {
    let Some(path)=editor.file_editor.path.clone() else{return};
    if let Some(index)=editor.project.custom_code.iter().position(|f|crate::editor::data::sources::source_path(f)==path){
        schema.code_sel=index;
        let plain=crate::editor::data::sources::is_server(&editor.project.custom_code[index]) || editor.project.custom_code[index].category==crate::editor::data::sources::CODE_FILES;
        if plain {crate::editor::data::sources::editor(local, schema, dart_preview, editor,ui);} else {crate::editor::code::custom_editor::workspace(local, schema, code_check, editor,ui,index);}
        return;
    }
    let Some(mut draft)=editor.file_editor.drafts.remove(&path) else {close(editor);return};
    let saved=configuration(&editor.project).files.get(&path).cloned().unwrap_or_default();
    if draft.settings==draft.baseline && saved!=draft.baseline {draft.settings=saved.clone();draft.baseline=saved.clone();}
    let bounds=ui.available_rect_before_wrap();
    let right_width=340.0_f32.min(bounds.width()*0.42).max(240.0);
    let right=egui::Rect::from_min_max(egui::pos2(bounds.right()-right_width,bounds.top()),bounds.max);
    let left=if editor.file_editor.settings_hidden {bounds} else {
        egui::Rect::from_min_max(bounds.min,egui::pos2(right.left()-6.0,bounds.bottom()))
    };
    ui.ctx().data_mut(|data|data.insert_temp(egui::Id::new("file_source_rect"),left));
    let errors=errors_for(&editor.project,&path,&draft.settings);
    let mut save=false;let mut discard=false;let mut closing=false;
    let mut reset=false;let mut open_dependencies=false;let mut vs_code=false;
    let [surface, border, text, muted] = fullapp_theme::colors(ui, [Role::FormSurface, Role::BuildCodeBorder, Role::FormText, Role::BuildCodeMuted]);
    if !editor.file_editor.settings_hidden {ui.scope_builder(egui::UiBuilder::new().id_salt(("file_settings",&path)).max_rect(right),|ui|{
        ui.set_clip_rect(right);
        egui::Frame::new().fill(surface).stroke(egui::Stroke::new(1.0,border)).corner_radius(12).show(ui,|ui|{
            ui.spacing_mut().item_spacing.y=0.0;
            ui.set_min_height((right.height()-2.0).max(0.0));ui.set_width((right.width()-2.0).max(0.0));
            egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                let icon_fill=color(ui,Role::BuildCodeIconFill);
                let icon=|ui:&mut Ui,glyph:&str,on:bool,tip:&str|ui.add_sized([26.0,32.0],egui::Button::new(RichText::new(glyph).family(egui::FontFamily::Name("lucide-light".into())).size(15.0).color(if on {text} else {muted})).frame(on).fill(icon_fill)).on_hover_text(tip);
                if icon(ui,"\u{e0cb}",editor.file_editor.references,&references_tip()).clicked(){editor.file_editor.references=!editor.file_editor.references;}
                if icon(ui,"\u{e129}",false,&t!("build-code-manage-project-dependencies")).clicked(){open_dependencies=true;}
                let (rect,vs)=ui.allocate_exact_size(egui::vec2(26.0,32.0),egui::Sense::click());
                let c=rect.center();let stroke=egui::Stroke::new(1.6,if vs.hovered(){text}else{muted});
                for (a,b) in [((5.0,-7.0),(5.0,7.0)),((5.0,-7.0),(-4.0,1.5)),((5.0,7.0),(-4.0,-1.5)),((-6.5,-3.5),(-4.0,-1.5)),((-6.5,3.5),(-4.0,1.5))] {
                    ui.painter().line_segment([c+egui::vec2(a.0,a.1),c+egui::vec2(b.0,b.1)],stroke);
                }
                if vs.on_hover_text(t!("build-code-open-in-vs-code")).clicked(){vs_code=true;}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    let enabled=saved!=draft.settings;
                    let accent=color(ui,Role::Accent);
                    let button=ui.add_enabled(enabled,egui::Button::new(t!("save")).fill(accent).min_size(egui::vec2(62.0,32.0)));
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("file_save_enabled"),enabled));
                    if button.clicked(){save=true;if !errors.is_empty(){editor.file_editor.save_attempted=Some(path.clone());}}
                    button.on_hover_text(if saved==draft.settings {t!("build-code-saved")}else{t!("build-code-unsaved-changes")});
                    if saved!=draft.settings && ui.add(egui::Button::new(t!("cancel")).min_size(egui::vec2(62.0,32.0)).stroke(egui::Stroke::new(1.0,border))).clicked(){editor.file_editor.discard_prompt=true;}
                });
                });
            });
            ui.separator();
            egui::Frame::new().inner_margin(12).show(ui,|ui|{
                ui.spacing_mut().item_spacing.y=6.0;
                ui.set_width((right.width()-26.0).max(0.0));
                ui.style_mut().wrap_mode=Some(egui::TextWrapMode::Wrap);
                egui::ScrollArea::vertical().id_salt("settings_scroll").auto_shrink([false,false]).max_height(ui.available_height().max(100.0)).show(ui,|ui|{
                    settings_ui(ui,&editor.project,&path,&mut draft.settings,&mut editor.file_editor);
                    if editor.file_editor.save_attempted.as_deref()==Some(path.as_str()) {let red=color(ui,Role::BuildEditorRed);for error in &errors {ui.colored_label(red,RichText::new(error).size(12.0));}}
                });
            });
        });
    });}
    ui.scope_builder(egui::UiBuilder::new().id_salt(("project_source",&path)).max_rect(left),|ui|{
        ui.set_clip_rect(left);
        egui::Frame::new().fill(surface).stroke(egui::Stroke::new(1.0,border)).corner_radius(12).show(ui,|ui|{
            ui.spacing_mut().item_spacing.y=0.0;
            ui.set_min_height((left.height()-2.0).max(0.0));ui.set_width((left.width()-2.0).max(0.0));
            let toolbar=egui::Frame::new().inner_margin(egui::Margin::symmetric(12,8)).show(ui,|ui|{
                ui.horizontal(|ui|{
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    let lock=RichText::new(crate::render::icon_glyph(if draft.settings.unlocked {"lock_open_outlined"}else{"lock_outline"}).to_string()).family(egui::FontFamily::Name("material".into())).size(16.0).color(muted);
                    let button=ui.add_sized([24.0,32.0],egui::Button::new(lock).frame(false)).on_hover_text(if draft.settings.unlocked {t!("build-code-lock-file")}else{t!("build-code-unlock-editing")});
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_toolbar","Lock")),button.rect));
                    if button.clicked(){editor.file_editor.lock_confirmation=Some(path.clone());}
                    let label=if editor.file_editor.settings_hidden {t!("build-code-show-settings")} else {t!("build-code-hide-settings")};
                    let glyph=if editor.file_editor.settings_hidden {'\u{e0ba}'} else {'\u{e0bb}'};
                    let button=ui.add_sized([24.0,32.0],egui::Button::new(RichText::new(glyph.to_string())
                        .family(egui::FontFamily::Name("lucide-light".into())).size(16.0).color(muted)).frame(false))
                        .on_hover_text(&label);
                    button.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,&label));
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("file_toolbar","Settings")),button.rect));
                    if button.clicked(){editor.file_editor.settings_hidden=!editor.file_editor.settings_hidden;}
                });
                });
            });
            ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("file_source_toolbar"),toolbar.response.rect));
            let menu_rect=egui::Rect::from_min_max(toolbar.response.rect.min,
                egui::pos2((toolbar.response.rect.right()-88.0).max(toolbar.response.rect.left()),toolbar.response.rect.bottom()));
            ui.interact(menu_rect,ui.id().with("source_commands"),egui::Sense::click()).context_menu(|ui|{
                if ui.button(t!("copy")).clicked(){ui.ctx().copy_text(render(&editor.project,&path,&draft.settings));ui.close();}
                if ui.button(t!("build-code-discard-changes")).clicked(){discard=true;ui.close();}
                if ui.button(t!("build-code-reset-file-settings")).clicked(){reset=true;ui.close();}
                if ui.button(t!("build-code-close-file")).clicked(){closing=true;ui.close();}
            });
            ui.separator();
            if draft.settings.unlocked {let soft=color(ui,Role::TextMuted);ui.label(RichText::new(if path==MAIN {t!("build-code-edit-main")}else{t!("build-code-edit-the-source-template")}).size(11.0).color(soft));}
            let mut source=if draft.settings.unlocked {editable_source(&editor.project,&path,&draft.settings)}else{render(&editor.project,&path,&draft.settings)};
            egui::Frame::new().inner_margin(egui::Margin::symmetric(30,0)).show(ui,|ui|{
            egui::ScrollArea::both().id_salt("source_scroll").auto_shrink([false,false]).max_height(ui.available_height().max(100.0)).show(ui,|ui|{
                ui.horizontal_top(|ui|{
                    let numbers=(1..=source.lines().count().max(1)).map(|n|n.to_string()).collect::<Vec<_>>().join("\n");
                    let mut number_job=egui::text::LayoutJob::simple(numbers,egui::FontId::monospace(12.0),muted,f32::INFINITY);
                    number_job.sections[0].format.line_height=Some(18.0);
                    ui.label(number_job);
                    ui.add_space(6.0);
                    if draft.settings.unlocked {
                        let mut layouter=|ui:&egui::Ui,text:&dyn egui::TextBuffer,_width:f32|{let job=source_highlight(ui.visuals(),text.as_str());ui.fonts_mut(|fonts|fonts.layout_job(job))};
                        if ui.add(egui::TextEdit::multiline(&mut source).id(egui::Id::new(("file_source",&path))).code_editor().font(egui::FontId::monospace(13.0)).layouter(&mut layouter).desired_width((left.width()-65.0).max(240.0)).desired_rows(35)).changed(){draft.settings.source=Some(source);}
                    } else {let job=source_highlight(ui.visuals(),&source);ui.add(egui::Label::new(job).extend());}
                });
            });
            });
        });
    });
    if editor.file_editor.lock_confirmation.as_deref()==Some(path.as_str()) {
        let locking=draft.settings.unlocked;
        let filename=path.rsplit('/').next().unwrap_or(&path);
        let verb=if locking {t!("build-code-lock")}else{t!("build-code-unlock")};
        egui::Modal::new(egui::Id::new("file_lock_confirmation")).show(ui.ctx(),|ui|{
            ui.set_max_width(420.0);
            ui.heading(if locking {t!("build-code-lock-file-question", file = filename.to_string())}else{t!("build-code-unlock-file-question", file = filename.to_string())});
            ui.add(egui::Label::new(if locking {
                t!("build-code-lock-overwrites", file = filename.to_string())
            }else{
                t!("build-code-unlock-manage-yourself", file = filename.to_string())
            }).wrap());
            ui.horizontal(|ui|{
                if ui.button(t!("cancel")).clicked(){editor.file_editor.lock_confirmation=None;}
                if ui.button(&verb).clicked(){
                    toggle_lock(&editor.project,&path,&mut draft.settings);
                    editor.file_editor.lock_confirmation=None;
                    save=true;
                }
            });
        });
    }
    if let Some((dialog_path,kind,mut name,mut body))=editor.file_editor.dialog.clone().filter(|d|d.0==path) {
        let (base,index)=match kind.split_once('#') {Some((k,i))=>(k.to_string(),i.parse::<usize>().ok()),None=>(kind.clone(),None)};
        if let Some(section)=sections(&path).iter().find(|s|s.kind==base) {
            let mut keep=true;let mut add=false;
            let backdrop=color(ui,Role::BuildCodeBackdrop);
            egui::Modal::new(egui::Id::new(("file_entry_dialog",&path))).backdrop_color(backdrop).frame(egui::Frame::popup(&ui.ctx().style()).fill(surface).corner_radius(14).inner_margin(28)).show(ui.ctx(),|ui|{
                ui.set_width(560.0);
                let [text, muted, border, fill, gutter, hint, accent, on_accent] = fullapp_theme::colors(ui, [Role::FormText, Role::BuildCodeMuted, Role::BuildCodeBorder, Role::BuildCodeDialogFill, Role::BuildCodeDialogGutter, Role::BuildCodeDialogHint, Role::Accent, Role::AccentText]);
                ui.horizontal(|ui|{
                    ui.label(RichText::new(ff(section.dialog)).family(egui::FontFamily::Name("storyboard-bold".into())).size(15.0).color(text));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        if ui.add(egui::Button::new(RichText::new("\u{e1b2}").family(egui::FontFamily::Name("lucide-light".into())).size(14.0).color(muted)).frame(false)).clicked(){keep=false;}
                    });
                });
                ui.add_space(14.0);
                ui.add_sized([560.0,32.0],egui::TextEdit::singleline(&mut name).hint_text(t!("build-code-property-name-hint")).vertical_align(egui::Align::Center));
                ui.add_space(14.0);
                egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0,border)).corner_radius(8).show(ui,|ui|{
                    ui.horizontal_top(|ui|{
                        let lines=body.lines().count().max(section.example.lines().count()).max(6);
                        egui::Frame::new().fill(gutter).inner_margin(egui::Margin{left:12,right:12,top:10,bottom:10}).show(ui,|ui|{
                            let numbers=(1..=lines).map(|n|n.to_string()).collect::<Vec<_>>().join("\n");
                            let mut job=egui::text::LayoutJob::simple(numbers,egui::FontId::monospace(12.5),text,f32::INFINITY);
                            job.sections[0].format.line_height=Some(21.0);
                            ui.label(job);
                        });
                        ui.add(egui::TextEdit::multiline(&mut body).hint_text(RichText::new(section.example).monospace().color(hint)).font(egui::FontId::monospace(13.0)).frame(false).desired_rows(lines.max(6)).desired_width(480.0).margin(egui::Margin::symmetric(8,10)));
                    });
                });
                ui.add_space(18.0);
                ui.horizontal(|ui|{
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                        if ui.add_enabled(!body.trim().is_empty(),egui::Button::new(RichText::new(t!("save")).color(on_accent)).fill(accent).min_size(egui::vec2(62.0,34.0))).clicked(){add=true;}
                        if ui.add(egui::Button::new(t!("cancel")).min_size(egui::vec2(72.0,34.0)).stroke(egui::Stroke::new(1.0,border))).clicked(){keep=false;}
                    });
                });
            });
            if add {
                let entry=FileEntry{kind:base.clone(),name:name.trim().to_string(),value:body.trim_end().to_string()};
                match index.filter(|i|*i<draft.settings.entries.len()) {Some(i)=>draft.settings.entries[i]=entry,None=>draft.settings.entries.push(entry)}
                editor.file_editor.dialog=None;
            } else if keep { editor.file_editor.dialog=Some((dialog_path,kind,name,body)); } else { editor.file_editor.dialog=None; }
        } else { editor.file_editor.dialog=None; }
    }
    if editor.file_editor.discard_prompt {
        egui::Modal::new(egui::Id::new("file_discard_prompt")).frame(egui::Frame::popup(&ui.ctx().style()).fill(surface).corner_radius(12).inner_margin(20)).show(ui.ctx(),|ui|{
            ui.set_width(330.0);
            let [text, border, accent, on_accent] = fullapp_theme::colors(ui, [Role::FormText, Role::BuildCodeBorder, Role::Accent, Role::AccentText]);
            ui.label(RichText::new(t!("build-code-discard-current-changes")).family(egui::FontFamily::Name("storyboard-bold".into())).size(14.0).color(text));
            ui.add_space(16.0);
            ui.horizontal(|ui|{
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ui.add(egui::Button::new(RichText::new(t!("yes")).color(on_accent)).fill(accent).min_size(egui::vec2(48.0,30.0))).clicked(){discard=true;editor.file_editor.discard_prompt=false;}
                    if ui.add(egui::Button::new(t!("cancel")).min_size(egui::vec2(62.0,30.0)).stroke(egui::Stroke::new(1.0,border))).clicked(){editor.file_editor.discard_prompt=false;}
                });
            });
        });
    }
    if open_dependencies { editor.toast(t!("build-code-dependencies-are-in-settings")); }
    if vs_code { editor.toast(t!("build-code-vs-code-needs-extension")); }
    if reset {draft.settings=FileSettings::default();}
    if discard {draft.settings=saved.clone();draft.baseline=saved;}
    if save && errors_for(&editor.project,&path,&draft.settings).is_empty() {
        if save_draft(editor,&path,&mut draft) { editor.file_editor.save_attempted=None; }
    }
    editor.file_editor.drafts.insert(path,draft);
    if closing {close(editor);}
    ui.allocate_rect(bounds,egui::Sense::hover());
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Project {
        let mut p=Project::blank("File settings");
        let mut action=crate::editor::code::custom::new_file(&p,"Actions");
        action.include_context=false;action.return_type="void".into();action.source.clear();crate::editor::code::custom::update_signature(&mut action);
        p.custom_code.push(action);p
    }
    #[test]
    fn failed_file_save_keeps_the_previous_configuration_and_retryable_draft() {
        let dir=crate::repo::root().join("target/test-scratch/file-save-failure");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker=dir.join("not-a-directory");
        std::fs::write(&blocker,b"block parent creation").unwrap();
        for existing in [false,true] {
            let ctx=egui::Context::default();
            let mut app=FlowApp::for_test_sample(&ctx);
            app.project.open(fixture());
            if existing {
                let mut configuration=configuration(&app.project);
                configuration.folders.push(Folder{name:"Saved folder".into(),..Default::default()});
                configuration.files.insert(MAIN.into(),FileSettings {variables:vec![FileVariable{name:"savedLabel".into(),ty:"String".into(),value:"Before".into()}],..Default::default()});
                store(app.project.setup(),&configuration);
            }
            let before=app.project.clone();
            let baseline=configuration(&app.project).files.remove(MAIN).unwrap_or_default();
            let mut draft=Draft{settings:baseline.clone(),baseline:baseline.clone()};
            draft.settings.variables.push(FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Keep this edit".into()});
            let edit=draft.settings.clone();
            app.no_save=false;
            app.path=Some(blocker.join("project.json"));
            assert!(!save_draft(&mut app,MAIN,&mut draft));
            assert_eq!(app.project,before);
            assert_eq!(draft.settings,edit);
            assert_eq!(draft.baseline,baseline);
            assert!(app.toasts.iter().any(|(message,_)|message.starts_with("Could not save project:")));
            assert!(!app.toasts.iter().any(|(message,_)|message=="File settings updated"));

            let path=dir.join(format!("retry-{existing}.json"));
            app.path=Some(path.clone());
            assert!(save_draft(&mut app,MAIN,&mut draft));
            let loaded=crate::core::model::project_from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
            assert_eq!(configuration(&loaded).files[MAIN],edit);
            assert_eq!(draft.baseline,edit);
            assert_eq!(configuration(&loaded).folders,configuration(&before).folders);
            assert_eq!(app.toasts.last().unwrap().0,"File settings updated");
        }
    }
    #[test]
    fn unlocked_main_replaces_only_startup_section_and_survives_reload() {
        let mut project=fixture();
        let mut settings=FileSettings {
            initial_actions:vec![project.custom_code[0].name.clone()],
            variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Custom launch".into()}],
            ..Default::default()
        };
        toggle_lock(&project,MAIN,&mut settings);
        let snapshot=settings.source.as_deref().unwrap();
        assert!(snapshot.starts_with("void main() async {\n"));
        assert_eq!(snapshot.matches("await startup_actions.").count(),1);
        assert!(!snapshot.contains("class MyApp"));
        let custom="Future<void> main() async {\n  WidgetsFlutterBinding.ensureInitialized();\n  debugPrint(launchLabel);\n  runApp(MyApp());\n}\n";
        settings.source=Some(custom.into());
        let mut configuration=configuration(&project);
        configuration.files.insert(MAIN.into(),settings.clone());
        store(&mut project,&configuration);
        let loaded:Project=serde_json::from_str(&serde_json::to_string(&project).unwrap()).unwrap();
        let loaded_settings=super::configuration(&loaded).files.remove(MAIN).unwrap();
        assert_eq!(loaded_settings,settings);
        let code=crate::export::codegen::main_file(&loaded).text;
        assert!(code.contains(custom));
        assert!(code.contains("const String launchLabel = 'Custom launch';"));
        assert!(code.contains("import 'package:flutter/material.dart';"));
        assert!(code.contains("class MyApp extends StatelessWidget"));
        assert_eq!(code.matches("main() async {").count(),1);
        assert!(!code.contains("await startup_actions."));
        assert!(errors_for(&loaded,MAIN,&loaded_settings).is_empty());
        for source in [Some(" \n\t".into()),None] {
            let blank=FileSettings{source,..loaded_settings.clone()};
            assert!(render(&loaded,MAIN,&blank).contains("await startup_actions."));
        }
        let mut relocked=loaded_settings;
        toggle_lock(&loaded,MAIN,&mut relocked);
        assert!(!relocked.unlocked);
        assert_eq!(relocked.source,None);
        let code=render(&loaded,MAIN,&relocked);
        assert!(code.contains("await startup_actions."));
        assert!(!code.contains("debugPrint(launchLabel)"));
    }
    #[test]
    fn legacy_source_migrates_to_unlocked_without_losing_platform_entries() {
        let mut project=fixture();
        let path="ios/Runner/Info.plist";
        let mut config=serde_json::json!({"files":{path:{"source":template(&project,path),"entries":[{"kind":"String","name":"CustomLabel","value":"Kept"}]}}});
        CONFIGURATION.set(&mut project,config.to_string());
        let migrated=configuration(&project);
        let settings=&migrated.files[path];
        assert!(settings.unlocked);
        assert_eq!(render(&project,path,settings).matches("<key>CustomLabel</key>").count(),1);
        config["files"][path]["unlocked"]=false.into();
        CONFIGURATION.set(&mut project,config.to_string());
        assert!(!configuration(&project).files[path].unlocked);
        let mut edited=settings.clone();
        toggle_lock(&project,path,&mut edited);
        assert_eq!(edited.source,None);
        assert_eq!(render(&project,path,&edited).matches("<key>CustomLabel</key>").count(),1);
    }
    #[test]
    fn startup_hooks_are_argument_free_ordered_and_exported_once() {
        let mut p=fixture();let name=p.custom_code[0].name.clone();
        let mut c=configuration(&p);
        c.files.insert(MAIN.into(),FileSettings{initial_actions:vec![name.clone()],final_actions:vec![name.clone()],variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Bob's app".into()}],..Default::default()});
        store(&mut p,&c);
        assert!(project_errors(&p).is_empty());
        let code=crate::export::codegen::main_file(&p).text;
        assert_eq!(code.matches("await startup_actions.").count(),2);
        assert!(code.find("WidgetsFlutterBinding.ensureInitialized();").unwrap()<code.find("await startup_actions.").unwrap());
        assert!(code.rfind("await startup_actions.").unwrap()<code.find("runApp(").unwrap());
        assert!(code.contains("const String launchLabel = 'Bob\\'s app';"));
        crate::editor::code::custom::rename_references(&mut p,"Actions",&name,"renamedAction");
        p.custom_code[0].name="renamedAction".into();crate::editor::code::custom::update_signature(&mut p.custom_code[0]);
        assert!(uses_action(&p,"renamedAction"));assert!(project_errors(&p).is_empty());
        p.custom_code[0].include_context=true;
        assert!(!project_errors(&p).is_empty());
        p.custom_code[0].include_context=false;p.custom_code[0].parameters.push(crate::editor::code::custom::Parameter{name:"argument".into(),..Default::default()});
        assert!(!project_errors(&p).is_empty());
    }
    #[test]
    fn history_rebases_startup_drafts_when_renaming_keeps_the_same_dart_path() {
        let mut before=fixture();
        let old=before.custom_code[0].name.clone();
        let new=format!("{}{}",old[..1].to_ascii_uppercase(),&old[1..]);
        let baseline=FileSettings{initial_actions:vec![old.clone()],..Default::default()};
        let settings=FileSettings{final_actions:vec![old.clone()],
            variables:vec![FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"Keep this edit".into()}],
            ..baseline.clone()};
        let mut config=configuration(&before);config.files.insert(MAIN.into(),baseline.clone());store(&mut before,&config);
        let mut after=before.clone();
        after.custom_code[0].name=new.clone();
        after.custom_code[0].source=crate::editor::data::sources::rename_identifier(&after.custom_code[0].source,&old,&new);
        crate::editor::code::custom::rename_references(&mut after,"Actions",&old,&new);
        assert_eq!(crate::editor::data::sources::source_path(&before.custom_code[0]),crate::editor::data::sources::source_path(&after.custom_code[0]));
        let mut state=EditorState::default();state.drafts.insert(MAIN.into(),Draft{settings:settings.clone(),baseline:baseline.clone()});
        reconcile_source_history(&mut state,&before,&after);
        let draft=&state.drafts[MAIN];
        assert_eq!(draft.settings.initial_actions,vec![new.clone()]);
        assert_eq!(draft.settings.final_actions,vec![new.clone()]);
        assert_eq!(draft.baseline.initial_actions,vec![new]);
        assert_eq!(draft.settings.variables,settings.variables);
        assert!(errors_for(&after,MAIN,&draft.settings).is_empty());
        assert_ne!(draft.settings,draft.baseline);
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings,settings);
        assert_eq!(state.drafts[MAIN].baseline,baseline);
    }
    #[test]
    fn recorded_source_renames_rebase_grouped_body_and_description_edits() {
        let before=fixture();let old=before.custom_code[0].name.clone();let new="renamedStartup";
        let mut after=before.clone();after.custom_code[0].name=new.into();
        after.custom_code[0].source=crate::editor::data::sources::rename_identifier(&after.custom_code[0].source,&old,new)
            .replace("// Add your code here.","debugPrint('Changed body');");
        after.custom_code[0].description="Changed in the same history transaction".into();
        let mut state=EditorState::default();
        state.drafts.insert(MAIN.into(),Draft{settings:FileSettings{initial_actions:vec![old.clone()],..Default::default()},baseline:Default::default()});
        rename_editor_references(&mut state,"Actions",&old,"intermediateStartup");
        rename_editor_references(&mut state,"Actions","intermediateStartup",new);
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![old.clone()]);
        reconcile_source_history(&mut state,&before,&after);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![new.to_string()]);
        assert!(errors_for(&after,MAIN,&state.drafts[MAIN].settings).is_empty());
        state.source_renames.clear();
        reconcile_source_history(&mut state,&after,&before);
        assert_eq!(state.drafts[MAIN].settings.initial_actions,vec![new.to_string()]);
    }
    #[test]
    fn action_reordering_uses_original_insertion_boundaries() {
        for (old,new,expected) in [
            (0,4,["b","c","d","a"]),
            (3,0,["d","a","b","c"]),
            (1,3,["a","c","b","d"]),
            (2,1,["a","c","b","d"]),
            (1,1,["a","b","c","d"]),
            (1,2,["a","b","c","d"]),
        ] {
            let mut names=["a","b","c","d"].map(str::to_string).to_vec();
            reorder_action(&mut names,old,new);
            assert_eq!(names,expected,"old={old} new={new}");
        }
    }
    #[test]
    fn file_variables_use_original_camel_case_then_shared_name_rules() {
        let reference:serde_json::Value=serde_json::from_str(include_str!("../../../../../evidence/file-explorer-deep20261111/reference-vectors.json")).unwrap();
        for row in reference["names"].as_array().unwrap() {
            let name=row["name"].as_str().unwrap();
            assert_eq!(variable_camel_case(name),row["camel"].as_str().unwrap(),"{name:?}");
        }
        for name in ["launchLabel","apiURL","aBC","variable1"] {assert_eq!(variable_name_error(name),None,"{name}");}
        assert_eq!(variable_name_error("launch_label"),Some("Variable name must be camelCase"));
        assert_eq!(variable_name_error("LaunchLabel"),Some("Variable name must be camelCase"));
        assert_eq!(variable_name_error("a"),Some("Name must be at least 2 characters long."));
        assert!(variable_name_error("class").is_some());
        let p=fixture();
        let mut settings=FileSettings{variables:vec![FileVariable{name:"launch_label".into(),ty:"String".into(),value:"Launch".into()}],..Default::default()};
        assert!(errors_for(&p,MAIN,&settings).iter().any(|e|e=="Variable name must be camelCase"));
        settings.variables[0].name="launchLabel".into();assert!(errors_for(&p,MAIN,&settings).is_empty());
        settings.variables.push(settings.variables[0].clone());assert!(!errors_for(&p,MAIN,&settings).is_empty());
    }
    #[test]
    fn placeholders_follow_original_nonempty_regex_and_keep_xml_escaping() {
        let reference:serde_json::Value=serde_json::from_str(include_str!("../../../../../evidence/file-explorer-deep20261111/reference-vectors.json")).unwrap();
        for row in reference["snippets"].as_array().unwrap() {
            let source=row["source"].as_str().unwrap();
            let names:Vec<_>=snippet_variables(source).into_iter().map(|(_,name)|name).collect();
            let expected:Vec<_>=row["matches"].as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect();
            assert_eq!(names,expected,"{source:?}");
        }
        let p=fixture();let path="ios/Runner/Info.plist";
        let mut settings=FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"LaunchMessage".into(),value:"Literal {{}} and {{".into()}],..Default::default()};
        assert!(errors_for(&p,path,&settings).is_empty());
        settings.entries[0].value="{{launchLabel}}".into();assert!(!errors_for(&p,path,&settings).is_empty());
        settings.variables.push(FileVariable{name:"launchLabel".into(),ty:"String".into(),value:"A & <B>".into()});
        assert!(errors_for(&p,path,&settings).is_empty());
        assert!(render(&p,path,&settings).contains("A &amp; &lt;B&gt;"));
    }
    #[test]
    fn xml_hooks_validate_fragments_and_export_siblings_without_deleting_named_keys() {
        assert_eq!(xml_body_error(""),Some("XML body cannot be empty".into()));
        assert_eq!(xml_body_error("   "),None);
        assert_eq!(xml_body_error("<key>Enabled</key><true/>"),None);
        assert!(xml_body_error("<key>Broken</dict>").unwrap().starts_with("Invalid XML body: "));
        assert_eq!(xml_body_error("<uses-permission android:name=\"android.permission.CAMERA\"/>"),None);
        let mut p=fixture();let path="ios/Runner/Info.plist";
        let settings=FileSettings{entries:vec![FileEntry{kind:"XML".into(),name:"CFBundleName".into(),value:"<key>CustomEnabled</key><true/>\n<key>CustomLabel</key><string>Hello</string>".into()}],..Default::default()};
        assert!(errors_for(&p,path,&settings).is_empty());
        let mut c=configuration(&p);c.files.insert(path.into(),settings);store(&mut p,&c);
        let dir=crate::repo::root().join("target/test-scratch/file-explorer-xml-hook");
        let _=std::fs::remove_dir_all(&dir);std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        std::fs::write(dir.join(path),template(&p,path)).unwrap();
        for _ in 0..2 {
            crate::export::codegen::export(&p,&dir).unwrap();
            let text=std::fs::read_to_string(dir.join(path)).unwrap();
            assert_eq!(text.matches("<key>CFBundleName</key>").count(),1);
            assert_eq!(text.matches("<key>CustomEnabled</key>").count(),1);
            assert_eq!(text.matches("<key>CustomLabel</key>").count(),1);
            assert!(xml_errors(path,&text).is_empty());
        }
    }
    #[test]
    fn all_reference_files_exist_and_bad_xml_or_duplicate_keys_cannot_save() {
        let p=fixture();assert_eq!(export_files(&p).len(),9);
        for (_,_,path) in FILES {assert!(errors_for(&p,path,&FileSettings::default()).is_empty(),"{path}");}
        let path="ios/Runner/Info.plist";
        let mut cfg=FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"NSCameraUsageDescription".into(),value:"Scan & attach <photos>".into()}],..Default::default()};
        assert!(errors_for(&p,path,&cfg).is_empty());assert!(render(&p,path,&cfg).contains("Scan &amp; attach &lt;photos&gt;"));
        cfg.entries[0].name="CFBundleName".into();assert!(!errors_for(&p,path,&cfg).is_empty());
        cfg.entries.clear();cfg.source=Some("<plist><dict><key>bad</dict>".into());assert!(!errors_for(&p,path,&cfg).is_empty());
        cfg.source=None;cfg.variables=vec![FileVariable{name:"two words".into(),ty:"Integer".into(),value:"1x".into()}];assert!(!errors_for(&p,path,&cfg).is_empty());
    }
    #[test]
    fn settings_roundtrip_export_and_preserve_scaffold_and_manual_changes() {
        let mut p=fixture();let path="ios/Runner/Info.plist";
        let mut c=configuration(&p);c.files.insert(path.into(),FileSettings{entries:vec![FileEntry{kind:"String".into(),name:"NSCameraUsageDescription".into(),value:"Take a photo".into()}],..Default::default()});store(&mut p,&c);
        p=serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();assert_eq!(configuration(&p),c);
        let dir=crate::repo::root().join("target/test-scratch/file-explorer-export");let _=std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ios/Runner")).unwrap();
        let source=template(&p,path).replace("<dict>","<dict>\n<!-- Existing scaffold retained -->");std::fs::write(dir.join(path),source).unwrap();
        crate::export::codegen::export(&p,&dir).unwrap();let first=std::fs::read_to_string(dir.join(path)).unwrap();
        assert!(first.contains("Existing scaffold retained"));assert!(first.contains("NSCameraUsageDescription"));
        crate::export::codegen::export(&p,&dir).unwrap();assert_eq!(std::fs::read_to_string(dir.join(path)).unwrap(),first);
        let manual=format!("{first}\n<!-- User edit -->\n");std::fs::write(dir.join(path),&manual).unwrap();
        c.files.get_mut(path).unwrap().entries[0].value="Updated photo message".into();store(&mut p,&c);
        let (_,kept)=crate::export::codegen::export_report(&p,&dir).unwrap();assert!(kept.iter().any(|f|f==path));assert_eq!(std::fs::read_to_string(dir.join(path)).unwrap(),manual);
    }
    #[test]
    fn activity_edits_target_the_existing_android_package_and_keep_external_edits() {
        let mut p=fixture();let path=FILES.iter().find(|f|f.1=="MainActivity.kt").unwrap().2;
        let dir=crate::repo::root().join("target/test-scratch/file-activity-export");let _=std::fs::remove_dir_all(&dir);
        let actual="android/app/src/main/kotlin/com/acme/client/MainActivity.kt";
        std::fs::create_dir_all(dir.join(actual).parent().unwrap()).unwrap();
        std::fs::write(dir.join(actual),"package com.acme.client\nimport io.flutter.embedding.android.FlutterActivity\nclass MainActivity : FlutterActivity()\n").unwrap();
        let manifest=template(&p,FILES[1].2).replace(&crate::core::model::bundle_id(&p),"com.acme.client");std::fs::write(dir.join(FILES[1].2),manifest).unwrap();
        crate::export::codegen::export(&p,&dir).unwrap();assert!(!dir.join(path).exists());
        let mut c=configuration(&p);c.files.insert(path.into(),FileSettings{source:Some(format!("{}\n// Activity edit\n",template(&p,path))),..Default::default()});store(&mut p,&c);
        crate::export::codegen::export(&p,&dir).unwrap();let exported=std::fs::read_to_string(dir.join(actual)).unwrap();
        assert!(exported.starts_with("package com.acme.client\n"));assert!(exported.contains("// Activity edit"));assert!(!dir.join(path).exists());
        let manual=format!("{exported}\n// External activity edit\n");std::fs::write(dir.join(actual),&manual).unwrap();
        c.files.get_mut(path).unwrap().source=Some(format!("{}\n// New builder edit\n",template(&p,path)));store(&mut p,&c);
        let (_,kept)=crate::export::codegen::export_report(&p,&dir).unwrap();assert!(kept.iter().any(|p|p==actual));assert_eq!(std::fs::read_to_string(dir.join(actual)).unwrap(),manual);
    }
}
