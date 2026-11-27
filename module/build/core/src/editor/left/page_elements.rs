//! The page elements of the palette's PAGE ELEMENTS besides the AppBar (crate::editor::property::app_bar): the FloatingActionButton, the
//! Drawer and the EndDrawer, as FlutterFlow Studio 7.2.44 adds, shows and edits them (evidence/parite/widgets/flutterflow
//! 66-fab, 67-drawer, 68-enddrawer): their settings kept with the page, their panel (a widget's head; Visibility, Padding,
//! Alignment, Value Key and FAB Properties for the button; Hide Drawer, Visibility and Drawer Properties for a drawer),
//! their look on the canvas and their code.

use crate::core::model::*;

pub use crate::core::model::page_options::{DrawerOptions, FabOptions};

// ---------------------------------------------------------------- code

/// `floatingActionButton: FloatingActionButton(…)` as FlutterFlow writes it: its colour, elevation, autofocus and
/// child Icon (`.extended` with the child as its label and the Icon section's icon), wrapped as its Visibility,
/// Opacity, Padding and Alignment ask.
pub fn fab_code(page: &Page, icon_code: &dyn Fn(&Node) -> String, color: &dyn Fn(&ColorRef) -> String, on_pressed: Option<&str>) -> Option<String> {
    page.fab.as_ref()?;
    let o = &page.fab_options;
    let child = match o.child.as_ref() {
        Some(c) => icon_code(c),
        None => format!("Icon(Icons.{}, color: {}, size: 24.0)", page.fab.as_deref().unwrap_or("add"), color(&ColorRef::theme("Info"))),
    };
    // Its actions (On Tap), else FlutterFlow's placeholder.
    let mut args = vec![match on_pressed {
        Some(code) => format!("onPressed: () async {{\n{code}          }}"),
        None => "onPressed: () {\n            print('FloatingActionButton pressed ...');\n          }".to_string(),
    }];
    args.push(format!("backgroundColor: {}", color(&o.color)));
    args.push(format!("elevation: {}", crate::render::shaders::dart_double(o.elevation as f64)));
    if o.autofocus { args.push("autofocus: true".into()); }
    // The original's canvas draws it round (Material 2's FAB); Material 3 squares it unless told.
    if !o.extended { args.push("shape: const CircleBorder()".into()); }
    for line in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { args.push(line.trim_end_matches(',').to_string()); }
    let mut code = if o.extended {
        let icon = if o.extended_icon.is_empty() { String::new() } else { format!("icon: Icon({}),\n          ", crate::editor::property::icon_picker::dart(&o.extended_icon)) };
        format!("FloatingActionButton.extended(\n          {}\n          {icon}label: {child},\n        )", args.iter().map(|a| format!("{a},")).collect::<Vec<_>>().join("\n          "))
    } else {
        format!("FloatingActionButton(\n          {}\n          child: {child},\n        )", args.iter().map(|a| format!("{a},")).collect::<Vec<_>>().join("\n          "))
    };
    if o.padding != [0.0; 4] {
        let [l, t, r, b] = o.padding.map(|v| crate::render::shaders::dart_double(v as f64));
        code = format!("Padding(\n          padding: EdgeInsetsDirectional.fromSTEB({l}, {t}, {r}, {b}),\n          child: {code},\n        )");
    }
    if let Some((x, y)) = o.alignment {
        code = format!("Align(\n          alignment: AlignmentDirectional({}, {}),\n          child: {code},\n        )", crate::render::shaders::dart_double(x as f64), crate::render::shaders::dart_double(y as f64));
    }
    let opacity = o.opacity.value.value.parse::<f64>().unwrap_or(1.0);
    if (opacity - 1.0).abs() > f64::EPSILON && o.opacity.value.variable.is_none() {
        code = format!("Opacity(\n          opacity: {},\n          child: {code},\n        )", crate::render::shaders::dart_double(opacity));
    }
    if !o.value_key.is_empty() { code = format!("KeyedSubtree(\n          key: const ValueKey('{}'),\n          child: {code},\n        )", o.value_key.replace('\'', "\\'")); }
    Some(code)
}

/// `Drawer(elevation: …, width: …, child: …)`: its elevation, its Width (a share of the screen for %), its opacity.
pub fn drawer_args(o: &DrawerOptions) -> Vec<String> {
    let mut args = vec![format!("elevation: {}", crate::render::shaders::dart_double(o.elevation as f64))];
    if o.width_infinite { args.push("width: double.infinity".into()); }
    else if let Some(w) = o.width {
        args.push(if o.width_percent { format!("width: MediaQuery.sizeOf(context).width * {}", crate::render::shaders::dart_double(w as f64 / 100.0)) }
            else { format!("width: {}", crate::render::shaders::dart_double(w as f64)) });
    }
    for line in o.additional.lines().map(str::trim).filter(|l| !l.is_empty()) { args.push(line.trim_end_matches(',').to_string()); }
    args
}
