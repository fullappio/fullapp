//! Diagnostic: which property edits change what the canvas draws. For every widget with a property
//! sheet, each sheet row and the common style fields are changed one at a time and the drawn shapes
//! compared. `cargo test --release render_check -- --nocapture` prints the edits the canvas ignores.

#[cfg(test)]
mod tests {
    use crate::core::model::{ColorRef, Kind, Node, Project};
    use crate::editor::property::widget_specs::F;

    fn drawn(project: &Project, node: &Node) -> String {
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let rt = crate::render::Runtime::default();
        let mut out = String::new();
        let output = ctx.run(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420.0, 900.0))), ..Default::default() }, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let painter = ui.painter().clone();
                let mut r = crate::render::Renderer::new(project, &rt, painter, false, 1.0, false, 0.0);
                r.draw(node, egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(380.0, 600.0)), 0);
            });
        });
        for s in &output.shapes { out.push_str(&format!("{:?}\n", s.shape)); }
        out
    }

    /// A different value for a sheet row, as the panel would write it.
    fn changed(f: &F) -> Option<String> {
        Some(match f {
            F::Switch(on) | F::Check(on) => (!on).to_string(),
            F::Num(v) => (v + 17.0).to_string(),
            F::Opt => "23".into(),
            F::Int(v) => (v + 3).to_string(),
            F::Dec(_) => "12.5".into(),
            F::Text(_) | F::Long(_) | F::Path(_) => "Zq changed".into(),
            F::Choice(options, def) => options.iter().find(|o| *o != def)?.to_string(),
            F::Seg(options, def) => options.iter().map(|o| o.1).find(|o| o != def)?.to_string(),
            F::Color(_) => "#ff0000ff".into(),
            F::Style(_) => "Display Large".into(),
            F::Icon(_) => "favorite".into(),
            F::Fit(_) => "Fill".into(),
            _ => return None,
        })
    }

    /// A field that failed Validate Form grows a line for its message and draws it.
    #[test]
    fn failed_fields_show_their_message() {
        let project = crate::core::model::project_from_template("Travel App", "Check");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let field = Node::new(Kind::TextField);
        let mut rt = crate::render::Runtime::default();
        rt.constants.insert(format!("error.{}", field.id), "Field is required".into());
        let mut size = egui::Vec2::ZERO;
        let mut plain = egui::Vec2::ZERO;
        ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut r = crate::render::Renderer::new(&project, &rt, ui.painter().clone(), false, 1.0, true, 0.0);
                size = r.size(&field, 380.0, f32::INFINITY);
                r.draw(&field, egui::Rect::from_min_size(egui::pos2(10.0, 10.0), size), 0);
                let no_error = crate::render::Runtime::default();
                plain = crate::render::Renderer::new(&project, &no_error, ui.painter().clone(), false, 1.0, true, 0.0).size(&field, 380.0, f32::INFINITY);
            });
        });
        // `_RenderDecoration`: the error line (Material 3's bodySmall, 16 high) 4 below the container.
        assert_eq!(size.y, plain.y + 20.0, "{size:?} {plain:?}");
        assert!(crate::render::layout::paint::painted_texts(&ctx).iter().any(|(t, _)| t == "Field is required"));
    }

    /// Without Loop, a Swipeable Stack has nothing left once every card is swiped.
    #[test]
    fn swipeable_stack_ends_without_loop() {
        let project = crate::core::model::project_from_template("Travel App", "Check");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        // Cards that draw something (a new stack's slots are empty placeholders).
        let mut stack = Node::new(Kind::SwipeableStack);
        stack.children = (0..3).map(|_| Node::new(Kind::Card)).collect();
        let count = stack.children.len();
        let drawn = |swiped: usize, looping: bool| {
            let mut n = stack.clone();
            n.props.spec.insert("loop".into(), looping.to_string());
            let mut rt = crate::render::Runtime::default();
            rt.vals.entry(n.id).or_default().sel = Some(swiped);
            let output = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut r = crate::render::Renderer::new(&project, &rt, ui.painter().clone(), false, 1.0, true, 0.0);
                    r.draw(&n, egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(360.0, 400.0)), 0);
                });
            });
            output.shapes.len()
        };
        assert!(count > 0);
        assert!(drawn(count, true) > drawn(count, false));
        assert!(drawn(count - 1, false) > drawn(count, false));
    }

    /// A sheet's own Width / Height rows size the widget on the canvas.
    #[test]
    fn sheet_width_and_height_size_the_widget() {
        let project = crate::core::model::project_from_template("Travel App", "Check");
        let ctx = egui::Context::default();
        crate::setup_style(&ctx);
        let rt = crate::render::Runtime::default();
        for kind in [Kind::Chart, Kind::Barcode, Kind::PlacePicker, Kind::LottieAnimation, Kind::RiveAnimation] {
            let mut n = Node::new(kind);
            n.props.spec.insert("w".into(), "250".into());
            n.props.spec.insert("h".into(), "120".into());
            let mut size = egui::Vec2::ZERO;
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut r = crate::render::Renderer::new(&project, &rt, ui.painter().clone(), false, 1.0, false, 0.0);
                    size = r.size(&n, 380.0, f32::INFINITY);
                });
            });
            assert_eq!(size, egui::vec2(250.0, 120.0), "{kind:?}");
        }
    }

    #[test]
    fn report_property_edits_the_canvas_ignores() {
        let project = crate::core::model::project_from_template("Travel App", "Check");
        let mut ignored: Vec<String> = vec![];
        let mut checked = 0;
        let kinds: Vec<Kind> = crate::core::model::PALETTE.iter().flat_map(|c| c.kinds.iter().copied()).collect();
        for kind in kinds {
            let mut base = Node::new(kind);
            // Content the looks apply to: a label and hint, a chosen option, flags shown.
            if kind == Kind::TextField { *base.props.label_mut() = "Label".into(); *base.props.hint_mut() = "Hint".into(); }
            if kind == Kind::RadioButton { base.props.form_mut().initial_option = base.props.options().first().cloned().unwrap_or_default(); }
            if kind == Kind::CheckboxGroup { let first = base.props.options().first().cloned().unwrap_or_default(); base.props.spec.insert("initial".into(), first); }
            if kind == Kind::LanguageSelector { base.props.spec.insert("hide_flags".into(), "false".into()); }
            // A wrapper's look needs something to wrap.
            if matches!(kind, Kind::Transform) && base.children.is_empty() { let mut t = Node::new(Kind::Text); *t.props.text_mut() = "Wrapped".into(); base.children.push(t); }
            if kind == Kind::Chart {
                for (key, v) in [("x_title", "Month"), ("y_title", "Sales"), ("x_labels", "true"), ("y_labels", "true"), ("legend", "2026")] { base.props.spec.insert(key.into(), v.into()); }
            }
            for row in crate::editor::property::widget_specs::rows(kind) {
                if row.key.is_empty() { continue; }
                let Some(mut value) = changed(&row.f) else { continue };
                // A row shown under a switch or a choice is tested with that condition met.
                let mut start = base.clone();
                for condition in row.when.split('&').filter(|c| !c.is_empty() && !c.contains("!=")) {
                    match condition.split_once('=') {
                        Some((key, v)) => { start.props.spec.insert(key.into(), v.into()); }
                        None => { start.props.spec.insert(condition.into(), "true".into()); }
                    }
                }
                // A switch the setup already turned on is tested by turning it off.
                if matches!(row.f, F::Switch(_) | F::Check(_)) && start.props.spec.get(row.key).is_some_and(|v| *v == value) { value = (value != "true").to_string(); }
                let before = drawn(&project, &start);
                let mut n = start.clone();
                n.props.spec.insert(row.key.into(), value.clone());
                checked += 1;
                if drawn(&project, &n) == before { ignored.push(format!("{:?}: {} ({}) = {value}", kind, row.label, row.key)); }
            }
            let before = drawn(&project, &base);
            // The style fields most panels share.
            let edits: Vec<(&str, Box<dyn Fn(&mut crate::core::model::WidgetProps)>)> = vec![
                ("Fill Color", Box::new(|p| *p.fill_mut() = ColorRef::Custom([255, 0, 0, 255]))),
                ("Color", Box::new(|p| *p.color_mut() = ColorRef::Custom([255, 0, 0, 255]))),
                ("Border Color", Box::new(|p| { *p.border_color_mut() = ColorRef::Custom([255, 0, 0, 255]); *p.border_width_mut() = 3.0; })),
                ("Border Radius", Box::new(|p| *p.radius_mut() = 19.0)),
                ("Text", Box::new(|p| *p.text_mut() = "Zq changed".into())),
                ("Font Size", Box::new(|p| *p.font_size_mut() = 31.0)),
                ("Padding", Box::new(|p| p.padding = [13.0; 4])),
            ];
            for (label, edit) in edits {
                let mut n = base.clone();
                edit(&mut n.props);
                checked += 1;
                if drawn(&project, &n) == before { ignored.push(format!("{:?}: {label} (common)", kind)); }
            }
        }
        println!("{checked} edits checked, {} ignored by the canvas:", ignored.len());
        for line in &ignored { println!("  {line}"); }
    }
}
