//! Custom classes read from the project's Dart code, and the "Custom Class Actions"
//! (CustomInterfaceMethodCallActionClass, hierarchyItemsInternal 0x244c680): Call Method, Set Field,
//! Call Static Method and Set Static Field. Code from createCustomInterfaceMethodCallCode 0x1143bb8,
//! the argument closure 0x1144c18 and getCustomInterfaceImportPath 0x25ad58; errors from
//! getCustomInterfaceMethodCallErrors 0x11b802c; editor from
//! CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8.
pub use fullapp_build_core::editor::data::custom_classes::*;
use crate::core::model::ActionCall;
use crate::editor::data::sources::SourceFile;
use eframe::egui::{self, RichText, Ui};

/// The action's settings (CustomInterfaceMethodCallPropertyWidgetState.build 0x204f5d8): Call
/// Type, Source, Method Name or Field Name, then Set Arguments or Set Value.
pub fn editor_ui(ui: &mut Ui, c: &mut ActionCall, sources: &[SourceFile], vars: &[String]) {
    let all = classes_in(sources);
    let label = |ui: &mut Ui, text: &str| { ui.label(RichText::new(text).color(crate::studio::MUTED).size(12.5)); };
    label(ui, "Call Type");
    let choices: [(&str, &str); 2] = if is_static(&c.kind) {
        [("class_call_static_method", "Call Static Method"), ("class_set_static_field", "Set Static Field")]
    } else {
        [("class_call_method", "Call Method"), ("class_set_field", "Set Field")]
    };
    let current = choices.iter().find(|(id, _)| *id == c.kind).map(|(_, l)| *l).unwrap_or("Unset");
    egui::ComboBox::from_id_salt("class_call_type").selected_text(current).width(280.0).show_ui(ui, |ui| {
        for (id, text) in choices {
            if ui.selectable_label(c.kind == id, text).clicked() && c.kind != id {
                c.kind = id.into();
                c.params.remove("member");
            }
        }
    });
    label(ui, "Source");
    if !is_static(&c.kind) {
        ui.label(RichText::new("Custom Class/Enum Instance").color(crate::studio::MUTED).size(11.5));
        let instance = c.params.entry("instance".into()).or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(instance).desired_width(220.0).hint_text("Variable"));
            ui.menu_button("{x}", |ui| {
                for var in vars {
                    if ui.button(var).clicked() { *instance = format!("{{{{{var}}}}}"); ui.close(); }
                }
            });
        });
        ui.label(RichText::new("Custom Class/Enum").color(crate::studio::MUTED).size(11.5));
    }
    let class = c.params.entry("class".into()).or_default();
    let before = class.clone();
    egui::ComboBox::from_id_salt("class_source").selected_text(if class.is_empty() { "Unset" } else { class.as_str() }).width(280.0).show_ui(ui, |ui| {
        for k in &all {
            ui.selectable_value(class, k.name.clone(), &k.name);
        }
    });
    if *class != before { c.params.remove("member"); }
    let Some(chosen) = all.iter().find(|k| k.name == c.get("class")).cloned() else { return };
    // _getCustomInterfaceMethodOptions 0x205061c / _getCustomInterfaceFieldOptions 0x2050448 /
    // _getCustomInterfaceSetterOptions 0x2050278.
    let options: Vec<&Member> = chosen
        .members
        .iter()
        .filter(|m| m.is_static == is_static(&c.kind) && (if is_method(&c.kind) { m.method } else { !m.method && m.settable }))
        .collect();
    label(ui, if is_method(&c.kind) { "Method Name" } else { "Field Name" });
    let member = c.params.entry("member".into()).or_default();
    egui::ComboBox::from_id_salt("class_member").selected_text(if member.is_empty() { "Unset" } else { member.as_str() }).width(280.0).show_ui(ui, |ui| {
        for m in &options {
            ui.selectable_value(member, m.name.clone(), &m.name);
        }
    });
    let Some(m) = options.iter().find(|m| m.name == c.get("member")) else { return };
    let mut file = SourceFile { name: m.name.clone(), ..Default::default() };
    if m.method {
        if m.args.is_empty() { return }
        label(ui, "Set Arguments");
        ui.label(RichText::new("Pass in the value(s), either from a specific value or variable.").color(crate::studio::MUTED).size(11.5));
        file.parameters = m.args.iter().map(|a| parameter(&a.name, &a.ty)).collect();
        crate::editor::code::custom::arguments_ui(ui, &file, &mut c.params, "arg:", vars);
    } else {
        label(ui, "Set Value");
        file.parameters = vec![parameter("value", &m.returns)];
        crate::editor::code::custom::arguments_ui(ui, &file, &mut c.params, "", vars);
    }
}
