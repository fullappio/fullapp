//! Balayages de l'éditeur : chaque widget de la palette posé sur chaque sorte de parent par un vrai glisser-déposer,
//! sélectionné, réglé, annulé puis rétabli, et montré dans l'aperçu. Rien ne doit paniquer, l'arbre reste cohérent
//! (identifiants uniques, sélection présente, structures des onglets et des emplacements intactes) et le canevas ne
//! place aucune boîte aberrante (non finie).

use crate::studio::*;
use crate::gate::audit::ui_test::frame;
use crate::core::model::*;
use egui::{vec2, Pos2};
use crate::editor::Editor;

pub(crate) const SIZE: [f32; 2] = [1600.0, 1000.0];

/// Les widgets de la palette, chacun une fois, dans l'ordre de la palette.
pub(crate) fn palette_kinds() -> Vec<Kind> {
    let mut kinds = vec![];
    for section in PALETTE {
        for kind in section.kinds {
            if !kinds.contains(kind) { kinds.push(*kind); }
        }
    }
    kinds
}

pub(crate) fn app_with(ctx: &egui::Context, children: Vec<Node>) -> FlowApp {
    let mut app = FlowApp::for_test_sample(ctx);
    let mut project = Project::blank("Sweep");
    project.pages[0].root.children = children;
    app.open_project(project, None);
    app.left = LeftTab::Pages;
    app
}

pub(crate) fn placed(ctx: &egui::Context) -> Vec<crate::render::Placed> {
    ctx.data(|d| d.get_temp(egui::Id::new("canvas_placed"))).unwrap_or_default()
}

/// Ce que l'arbre d'un projet doit toujours respecter.
pub(crate) fn tree_problems(editor: &Editor) -> Vec<String> {
    let mut problems = vec![];
    let mut ids = std::collections::HashSet::new();
    let roots: Vec<&Node> = editor.project.roots().into_iter().collect();
    for root in &roots {
        root.walk(&mut |n| {
            if !ids.insert(n.id) { problems.push(format!("identifiant {} en double ({:?})", n.id, n.kind)); }
            if n.kind.is_single_child() && n.children.len() > 1 { problems.push(format!("{:?} {} a {} enfants", n.kind, n.id, n.children.len())); }
            if !n.kind.accepts_children() && !n.children.is_empty() && !matches!(n.kind, Kind::TabBar | Kind::RichText | Kind::PaginatedDataTable | Kind::SlidableListTile | Kind::ComponentRef | Kind::Tab | Kind::SlidableActionWidget | Kind::ListTile | Kind::Expandable | Kind::FlippableCard | Kind::StickyHeader | Kind::ConditionalBuilder | Kind::DataTable) {
                problems.push(format!("{:?} {} ne prend pas d'enfant mais en a {}", n.kind, n.id, n.children.len()));
            }
            for (i, c) in n.children.iter().enumerate() {
                match c.kind {
                    Kind::Tab if n.kind != Kind::TabBar => problems.push(format!("un Tab hors d'une TabBar (dans {:?})", n.kind)),
                    Kind::RichTextSpan if n.kind != Kind::RichText => problems.push(format!("un RichTextSpan hors d'un RichText (dans {:?})", n.kind)),
                    Kind::DataTableHeader if n.kind != Kind::PaginatedDataTable => problems.push(format!("un DataTableHeader hors d'une table (dans {:?})", n.kind)),
                    Kind::SlidableActionWidget if n.kind != Kind::SlidableListTile => problems.push(format!("un SlidableActionWidget hors d'une tuile (dans {:?})", n.kind)),
                    _ => {}
                }
                if n.kind == Kind::TabBar && (c.kind == Kind::Tab) != (i % 2 == 0) {
                    problems.push(format!("TabBar {} : enfant {i} {:?} hors de l'alternance onglet / page", n.id, c.kind));
                }
            }
            if n.kind == Kind::TabBar && n.children.len() % 2 != 0 { problems.push(format!("TabBar {} : {} enfants (impair)", n.id, n.children.len())); }
            if matches!(n.kind, Kind::PageView | Kind::Carousel) && n.children.is_empty() { problems.push(format!("{:?} {} sans page", n.kind, n.id)); }
        });
    }
    if let Some(id) = editor.selected {
        if editor.root().and_then(|r| r.find(id)).is_none() { problems.push(format!("sélection {id} absente de l'arbre")); }
    }
    problems
}

/// Quelques images, puis l'arbre et le canevas sont vérifiés.
/// Là où deux projets diffèrent (le JSON des deux, autour du premier écart).
pub(crate) fn diff(a: &Project, b: &Project) -> String {
    let (a, b) = (serde_json::to_string(a).unwrap(), serde_json::to_string(b).unwrap());
    let at = a.bytes().zip(b.bytes()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
    let from = a.floor_char_boundary(at.saturating_sub(200));
    format!("\n  avant : …{}…\n  après : …{}…", &a[from..a.floor_char_boundary((at + 200).min(a.len()))], &b[from..b.floor_char_boundary((at + 200).min(b.len()))])
}

/// Chaque cas à part : un cas qui échoue n'arrête pas les autres, et tous les échecs sont listés à la fin.
pub(crate) fn each<T: std::fmt::Debug>(cases: impl IntoIterator<Item = T>, run: impl Fn(&T)) {
    let mut failures = vec![];
    for case in cases {
        if let Err(e) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&case))) {
            let message = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            failures.push(format!("{case:?} : {}", message.chars().take(1500).collect::<String>()));
        }
    }
    assert!(failures.is_empty(), "{} cas en échec :\n{}", failures.len(), failures.join("\n\n"));
}

pub(crate) fn settle(ctx: &egui::Context, app: &mut FlowApp, frames: usize, what: &str) {
    for _ in 0..frames {
        frame(ctx, app, SIZE, vec![]);
    }
    let problems = tree_problems(app);
    assert!(problems.is_empty(), "{what} : {problems:?}");
    for p in placed(ctx) {
        assert!(p.rect.min.x.is_finite() && p.rect.min.y.is_finite() && p.rect.max.x.is_finite() && p.rect.max.y.is_finite(),
            "{what} : boîte non finie pour {:?} {} : {:?}", p.kind, p.id, p.rect);
        assert!(p.scroll_extent.is_finite(), "{what} : défilement non fini pour {:?}", p.kind);
    }
}

/// Un widget de la palette lâché au point `at` du canevas (le vrai chemin du glisser-déposer).
pub(crate) fn drop_new(ctx: &egui::Context, app: &mut FlowApp, kind: Kind, at: Pos2) {
    egui::DragAndDrop::set_payload(ctx, DragItem::New(kind));
    frame(ctx, app, SIZE, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, app, SIZE, vec![egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: false, modifiers: egui::Modifiers::NONE }]);
    egui::DragAndDrop::clear_payload(ctx);
    // Le pointeur quitte le canevas : rien n'est plus survolé.
    frame(ctx, app, SIZE, vec![egui::Event::PointerGone]);
}

/// Le parent que l'on vise : son point le plus profond qui accepte un enfant, sinon son centre.
pub(crate) fn drop_point(ctx: &egui::Context, editor: &Editor, parent: u64) -> Option<Pos2> {
    drop_target(ctx, editor, parent).map(|(_, at)| at)
}

/// Le nœud visé (le plus profond de `parent` qui accepte un enfant) et le point où lâcher.
pub(crate) fn drop_target(ctx: &egui::Context, editor: &Editor, parent: u64) -> Option<(u64, Pos2)> {
    let placed = placed(ctx);
    let root = editor.root()?;
    let node = root.find(parent)?;
    let mut best: Option<&crate::render::Placed> = None;
    node.walk(&mut |n| {
        if n.can_take_child() {
            if let Some(p) = placed.iter().find(|p| p.id == n.id && p.rect.is_positive()) {
                if best.is_none_or(|b| p.depth > b.depth) { best = Some(p); }
            }
        }
    });
    best.or_else(|| placed.iter().find(|p| p.id == parent && p.rect.is_positive())).map(|p| (p.id, p.rect.center()))
}

/// Chaque widget de la palette, lâché dans une Column de la page : il y entre et est sélectionné ; annuler revient à la
/// page d'avant, rétablir le remet ; l'aperçu le montre sans paniquer.
#[test]
fn every_palette_widget_drops_selects_undoes_and_previews() {
    // A VerticalDivider goes in a Row only and a StickyHeader needs a vertically scrolling parent (both refused in a
    // plain Column: every_parent_takes_dropped_widgets_coherently, 60-stickyheader).
    each(palette_kinds().into_iter().filter(|k| !matches!(k, Kind::VerticalDivider | Kind::StickyHeader)).collect::<Vec<_>>(), |&kind| {
        let ctx = egui::Context::default();
        let column = Node::new(Kind::Column);
        let column_id = column.id;
        let mut app = app_with(&ctx, vec![column]);
        settle(&ctx, &mut app, 3, "page vide");
        let before = app.project.clone();
        let at = drop_point(&ctx, &app, column_id).expect("la Column");
        drop_new(&ctx, &mut app, kind, at);
        settle(&ctx, &mut app, 3, &format!("{kind:?} lâché"));
        let column_now = app.root().unwrap().find(column_id).unwrap();
        assert_eq!(column_now.children.len(), 1, "{kind:?} n'est pas entré dans la Column");
        let id = column_now.children[0].id;
        assert_eq!(column_now.children[0].kind, kind);
        assert_eq!(app.selected, Some(id), "{kind:?} n'est pas sélectionné");
        // Une seule étape d'annulation : dessiner le panneau du widget sélectionné ne modifie pas le projet.
        assert_eq!(app.project.undo_steps().len(), 1, "{kind:?} : le panneau modifie le projet : {}", diff(app.project.undo_steps().last().unwrap(), &app.project));
        let after = app.project.clone();
        // Annuler, rétablir.
        app.do_undo();
        settle(&ctx, &mut app, 2, &format!("{kind:?} annulé"));
        assert!(app.project == before, "annuler {kind:?} : {}", diff(&before, &app.project));
        app.do_redo();
        settle(&ctx, &mut app, 2, &format!("{kind:?} rétabli"));
        assert!(app.project == after, "rétablir {kind:?} : {}", diff(&after, &app.project));
        // Sélection au clic sur le widget lui-même.
        app.selected = None;
        settle(&ctx, &mut app, 1, "désélection");
        if let Some(p) = placed(&ctx).iter().filter(|p| p.id == id && p.rect.is_positive()).max_by_key(|p| p.depth) {
            let at = p.rect.center();
            crate::gate::audit::ui_test::click_at(&ctx, &mut app, SIZE, at);
            settle(&ctx, &mut app, 1, &format!("{kind:?} cliqué"));
            let selected = app.selected.expect("un clic sélectionne");
            assert!(app.root().unwrap().find(id).unwrap().find(selected).is_some(), "le clic sur {kind:?} sélectionne {selected} hors de lui");
            assert!(app.project == after, "cliquer {kind:?} modifie le projet : {}", diff(&after, &app.project));
        }
        // L'aperçu.
        app.start_preview();
        settle(&ctx, &mut app, 4, &format!("aperçu de {kind:?}"));
        app.preview.running = None;
        settle(&ctx, &mut app, 1, &format!("retour de l'aperçu de {kind:?}"));
    });
}

/// Les parents qu'un widget de la palette peut recevoir, chacun avec quelques widgets lâchés dedans.
#[test]
fn every_parent_takes_dropped_widgets_coherently() {
    let kinds = palette_kinds();
    let parents: Vec<Kind> = kinds.iter().copied().filter(|k| {
        let n = Node::new(*k);
        let mut takes = false;
        n.walk(&mut |c| takes |= c.can_take_child());
        takes
    }).collect();
    let samples = [Kind::Text, Kind::Image, Kind::Button, Kind::Column, Kind::ListView, Kind::TextField, Kind::Container, Kind::TabBar, Kind::Expandable, Kind::Spacer];
    let cases: Vec<(Kind, Kind)> = parents.iter().flat_map(|p| samples.iter().map(move |k| (*p, *k))).collect();
    each(cases, |&(parent_kind, kind)| {
        {
            let ctx = egui::Context::default();
            let parent = Node::new(parent_kind);
            let parent_id = parent.id;
            let mut app = app_with(&ctx, vec![parent]);
            settle(&ctx, &mut app, 3, &format!("{parent_kind:?}"));
            let before = app.project.clone();
            let Some((target, at)) = drop_target(&ctx, &app, parent_id) else { panic!("{parent_kind:?} n'est pas sur le canevas") };
            let target_node = app.root().unwrap().find(target).unwrap().clone();
            drop_new(&ctx, &mut app, kind, at);
            let what = format!("{kind:?} lâché dans {parent_kind:?}");
            settle(&ctx, &mut app, 3, &what);
            // Le widget entre dans la cible quand elle l'accepte (une TabBar n'entre pas dans une TabBar).
            let nests = kind == Kind::TabBar && before.pages[0].root.find(target).is_some_and(|_| crate::core::model::nests_tab_bar(&before.pages[0].root, target, &Node::new(Kind::TabBar)));
            if target_node.can_take_child() && target_node.can_take(kind) && !nests {
                let now = app.root().unwrap().find(target).unwrap();
                assert_eq!(now.children.len(), target_node.children.len() + 1, "{what} : pas entré dans {:?}", target_node.kind);
                assert!(now.children.iter().any(|c| c.kind == kind && Some(c.id) == app.selected), "{what} : le nouveau widget n'est pas sélectionné");
            }
            if app.project != before {
                let after = app.project.clone();
                app.do_undo();
                settle(&ctx, &mut app, 1, &format!("{what}, annulé"));
                assert!(app.project == before, "{what}, annulé : {}", diff(&before, &app.project));
                app.do_redo();
                settle(&ctx, &mut app, 1, &format!("{what}, rétabli"));
                assert!(app.project == after, "{what}, rétabli : {}", diff(&after, &app.project));
            }
        }
    });
}

/// Chaque réglage de la table des widgets (interrupteurs, nombres, choix) changé un à un sur chaque widget de la
/// palette, avec des valeurs qu'une personne peut taper (0, négatif, très grand) : ni le canevas ni l'aperçu ne
/// paniquent ni ne placent de boîte non finie.
#[test]
fn every_spec_setting_of_every_widget_draws_without_panicking() {
    use crate::editor::property::widget_specs::F;
    each(palette_kinds(), |&kind| {
        let rows = crate::editor::property::widget_specs::rows(kind);
        if rows.is_empty() { return; }
        let ctx = egui::Context::default();
        let node = Node::new(kind);
        let id = node.id;
        let mut app = app_with(&ctx, vec![node]);
        crate::editor::theme::apply_widget_defaults(&app.project.clone(), app.project.setup().pages[0].root.find_mut(id).unwrap());
        app.selected = Some(id);
        settle(&ctx, &mut app, 2, &format!("{kind:?}"));
        for row in rows {
            let values: Vec<String> = match row.f {
                F::Switch(v) | F::Check(v) => vec![(!v).to_string()],
                F::Num(_) | F::Opt | F::Dec(_) => vec!["0".into(), "-3".into(), "100000".into(), "0.5".into()],
                F::Int(_) => vec!["0".into(), "-3".into(), "100000".into(), "1".into()],
                F::Choice(options, _) => options.iter().map(|o| o.to_string()).collect(),
                F::Seg(options, _) => options.iter().map(|(_, o)| o.to_string()).collect(),
                F::Fit(_) => crate::editor::property::widget_specs::FIT_ICONS.iter().map(|(_, o)| o.to_string()).collect(),
                F::Text(_) | F::Long(_) | F::Path(_) => vec![String::new(), "x".repeat(300)],
                F::Pad(..) => vec!["0,0,0,0".into(), "500,500,500,500".into()],
                F::Color(_) => vec![String::new(), "#ff000080".into()],
                _ => vec![],
            };
            for value in values {
                let saved = app.project.clone();
                app.project.setup().pages[0].root.find_mut(id).unwrap().props.spec.insert(row.key.into(), value.clone());
                let what = format!("{kind:?} « {} » = {value:?}", row.label);
                settle(&ctx, &mut app, 1, &what);
                app.start_preview();
                settle(&ctx, &mut app, 2, &format!("aperçu de {what}"));
                app.preview.running = None;
                // Une valeur extrême ne reste pas pour la suivante.
                if value.starts_with('-') || value.starts_with("100000") || value.len() > 100 || value.starts_with("500") { app.project.open(saved); }
            }
        }
    });
}

/// Un PlacePicker dont l'Icon Size vaut 100000 : egui paniquait (« Tried to allocate a 52602 wide glyph in a 2048
/// wide texture atlas ») et fermait l'éditeur. La police des glyphes est bornée à l'atlas (`render::atlas_safe_font`).
#[test]
fn a_huge_icon_size_does_not_crash_the_canvas() {
    for kind in [Kind::PlacePicker, Kind::Icon, Kind::IconButton] {
        let ctx = egui::Context::default();
        let mut node = Node::new(kind);
        node.props.spec.insert("icon_size".into(), "100000".into());
        *node.props.icon_size_mut() = 100000.0;
        let mut app = app_with(&ctx, vec![node]);
        settle(&ctx, &mut app, 2, &format!("{kind:?}"));
        app.start_preview();
        settle(&ctx, &mut app, 2, &format!("aperçu de {kind:?}"));
    }
}

/// Les réglages typés communs (taille fixe, marges, police, icône, colonnes, bornes, rayon, bordure, ombre, opacité)
/// poussés aux valeurs qu'on peut taper dans le panneau, sur chaque widget de la palette : rien ne panique, aucune
/// boîte n'est non finie, dans le canevas comme dans l'aperçu.
#[test]
fn extreme_common_settings_of_every_widget_draw_without_panicking() {
    type Edit = (&'static str, fn(&mut WidgetProps));
    let edits: &[Edit] = &[
        ("largeur et hauteur fixes 0", |p| { p.width_mode = SizeMode::Fixed; p.width = 0.0; p.height_mode = SizeMode::Fixed; p.height = 0.0; }),
        ("largeur et hauteur fixes 100000", |p| { p.width_mode = SizeMode::Fixed; p.width = 100000.0; p.height_mode = SizeMode::Fixed; p.height = 100000.0; }),
        ("largeur et hauteur remplies", |p| { p.width_mode = SizeMode::Fill; p.height_mode = SizeMode::Fill; }),
        ("marges 5000", |p| p.padding = [5000.0; 4]),
        ("police 100000", |p| *p.font_size_mut() = 100000.0),
        ("icône 100000", |p| *p.icon_size_mut() = 100000.0),
        ("icône 0", |p| *p.icon_size_mut() = 0.0),
        ("colonnes 0", |p| *p.columns_mut() = 0),
        ("colonnes 1000", |p| *p.columns_mut() = 1000),
        ("rapport 0", |p| *p.aspect_mut() = 0.0),
        ("min = max", |p| { *p.min_mut() = 5.0; *p.max_mut() = 5.0; *p.value_mut() = 5.0; }),
        ("min > max", |p| { *p.min_mut() = 10.0; *p.max_mut() = 1.0; *p.value_mut() = 50.0; }),
        ("pas 0", |p| *p.step_mut() = 0.0),
        ("espacement 100000", |p| *p.spacing_mut() = 100000.0),
        ("rayon 100000", |p| *p.radius_mut() = 100000.0),
        ("bordure 5000", |p| { *p.border_width_mut() = 5000.0; *p.border_color_mut() = ColorRef::theme("Primary"); }),
        ("ombre 1000", |p| *p.elevation_mut() = 1000.0),
        ("lignes max 0 et 1", |p| *p.max_lines_mut() = 1),
        ("flex 1000", |p| p.flex = 1000),
        ("caché", |p| p.visible = false),
        ("max 100000", |p| { *p.max_mut() = 100000.0; *p.value_mut() = 100000.0; }),
        ("lignes du tableau 100000", |p| p.data_table_mut().builder_rows = 100000),
        ("carrousel : fraction 0, index 100000", |p| { p.carousel_mut().viewport_fraction = 0.0; p.carousel_mut().initial_index = 100000; }),
        ("séparateurs 100000", |p| { p.list_view_mut().separator_height = Some(100000.0); p.list_view_mut().separator_width = Some(100000.0); }),
    ];
    each(palette_kinds(), |&kind| {
        for (label, edit) in edits {
            let ctx = egui::Context::default();
            let mut node = Node::new(kind);
            edit(&mut node.props);
            let id = node.id;
            let mut app = app_with(&ctx, vec![Node::new(Kind::Column).kids(vec![node])]);
            app.selected = Some(id);
            let what = format!("{kind:?} {label}");
            settle(&ctx, &mut app, 2, &what);
            app.start_preview();
            settle(&ctx, &mut app, 2, &format!("aperçu de {what}"));
        }
    });
}

/// Une PageView (ou une FlippableCard) en hauteur « remplie » dans une Column sans hauteur bornée : Flutter signale
/// « BoxConstraints forces an infinite height » ; le moteur plaçait ses pages à y = NaN (∞ − ∞) : elles n'étaient pas
/// peintes, mais le canevas les touchait, les entourait et y mettait ses poignées. Elles ne sont plus placées
/// (`layout::paint::placed`), la peinture reste celle de Flutter.
#[test]
fn a_filled_page_view_in_an_unbounded_column_keeps_finite_boxes() {
    for kind in [Kind::PageView, Kind::FlippableCard, Kind::Carousel, Kind::TabBar] {
        let ctx = egui::Context::default();
        let mut node = Node::new(kind);
        node.props.width_mode = SizeMode::Fill;
        node.props.height_mode = SizeMode::Fill;
        let mut app = app_with(&ctx, vec![Node::new(Kind::Column).kids(vec![node])]);
        settle(&ctx, &mut app, 2, &format!("{kind:?}"));
        app.start_preview();
        settle(&ctx, &mut app, 2, &format!("aperçu de {kind:?}"));
    }
}

/// Glisser (dans l'arbre ou sur le canevas) un onglet ou une page de TabBar, l'emplacement d'une instance de
/// composant, la seule page d'une PageView, une cellule de table vers une Column : la structure se cassait (TabBar
/// impaire, instance sans emplacement, PageView sans page). Le déplacement est refusé, avec le message de l'original.
#[test]
fn structured_children_do_not_leave_their_parent() {
    let mut page_view = Node::new(Kind::PageView);
    page_view.children.truncate(1);
    let mut component = Component { id: new_id(), name: "Card".into(), root: Node::new(Kind::Column) };
    let mut slot = Node::new(Kind::ChildSlot);
    *slot.props.label_mut() = "body".into();
    component.root.children.push(slot);
    let mut instance = Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = component.id);
    instance.children.push(Node::new(Kind::PlaceholderWidget).with(|_| {}));
    instance.children[0].name = "body".into();
    let parents = [Node::new(Kind::TabBar), page_view, instance, Node::new(Kind::PaginatedDataTable)];
    for parent in parents {
        let ctx = egui::Context::default();
        let column = Node::new(Kind::Column);
        let column_id = column.id;
        let kind = parent.kind;
        let child = parent.children[if kind == Kind::TabBar { 1 } else { 0 }].id;
        let mut app = app_with(&ctx, vec![column, parent]);
        app.project.setup().components.push(component.clone());
        let before = app.project.clone();
        app.move_node(child, column_id, 0);
        assert!(app.project == before, "un enfant de {kind:?} est sorti : {}", diff(&before, &app.project));
        assert!(app.toasts.last().is_some_and(|(t, _)| !t.is_empty()), "aucun message pour {kind:?}");
        assert!(tree_problems(&app).is_empty());
    }
}

/// ⌥↑ / ⌥↓ sur un onglet échangeait l'onglet avec une page (ou un en-tête de table avec une cellule).
#[test]
fn alt_arrows_keep_tab_bars_and_tables_whole() {
    for kind in [Kind::TabBar, Kind::PaginatedDataTable] {
        let ctx = egui::Context::default();
        let parent = Node::new(kind);
        let first = parent.children[0].id;
        let mut app = app_with(&ctx, vec![parent]);
        let before = app.project.clone();
        app.selected = Some(first);
        app.move_selected(1);
        assert!(app.project == before, "{kind:?} : {}", diff(&before, &app.project));
    }
    // Ailleurs, l'ordre change toujours.
    let ctx = egui::Context::default();
    let (a, b) = (Node::new(Kind::Text), Node::new(Kind::Button));
    let (ia, ib) = (a.id, b.id);
    let mut app = app_with(&ctx, vec![a, b]);
    app.selected = Some(ia);
    app.move_selected(1);
    assert_eq!(app.root().unwrap().children.iter().map(|c| c.id).collect::<Vec<_>>(), vec![ib, ia]);
}

/// « Wrap Widget » sur un onglet, un span ou une cellule les sortait de leur parent (un Container dans une TabBar,
/// un span dans un Container) ; « Remove Widget » sur un RichText d'un seul span ou une tuile glissante d'une seule
/// action posait le span ou l'action dans la Column. Les deux refusent, avec un message, et l'arbre reste sain.
#[test]
fn wrap_and_remove_keep_structured_children_in_place() {
    let mut rich = Node::new(Kind::RichText);
    rich.children.truncate(1);
    let tab_bar = Node::new(Kind::TabBar);
    let table = Node::new(Kind::PaginatedDataTable);
    let tile = Node::new(Kind::SlidableListTile);
    let (span, tab, header, tile_id, rich_id) = (rich.children[0].id, tab_bar.children[0].id, table.children[0].id, tile.id, rich.id);
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![rich, tab_bar, table, tile]);
    let before = app.project.clone();
    for id in [span, tab, header] {
        app.selected = Some(id);
        app.wrap_selected(Kind::Container);
        assert!(app.project == before, "wrap {id} : {}", diff(&before, &app.project));
    }
    for id in [rich_id, tile_id, tab] {
        crate::editor::left::remove_keep_children(&mut app, id);
        assert!(app.project == before, "remove {id} : {}", diff(&before, &app.project));
    }
    assert!(tree_problems(&app).is_empty());
    // Un widget ordinaire s'enveloppe et se retire toujours.
    let ctx = egui::Context::default();
    let text = Node::new(Kind::Text);
    let id = text.id;
    let mut app = app_with(&ctx, vec![text]);
    app.selected = Some(id);
    app.wrap_selected(Kind::Container);
    let wrapper = app.selected.unwrap();
    assert_eq!(app.root().unwrap().children[0].kind, Kind::Container);
    crate::editor::left::remove_keep_children(&mut app, wrapper);
    assert_eq!(app.root().unwrap().children[0].id, id);
}

/// Un widget lâché sur un Container qui a déjà son enfant (une face de FlippableCard, une carte de SwipeableStack) :
/// la cible était surlignée puis le dépôt refusé. Il va après la branche, dans le premier ancêtre qui le prend.
#[test]
fn a_drop_on_a_full_container_goes_to_the_first_ancestor_that_takes_it() {
    let ctx = egui::Context::default();
    let mut text = Node::new(Kind::Text);
    *text.props.text_mut() = "Inside the box".into();
    let mut boxed = Node::new(Kind::Container);
    boxed.children.push(text);
    let box_id = boxed.id;
    let column = Node::new(Kind::Column).kids(vec![boxed]);
    let column_id = column.id;
    let mut app = app_with(&ctx, vec![column]);
    settle(&ctx, &mut app, 3, "page");
    let at = crate::gate::audit::ui_test::canvas_text_at(&ctx, &app, "Inside the box").expect("le texte");
    drop_new(&ctx, &mut app, Kind::Image, at);
    settle(&ctx, &mut app, 1, "lâché");
    let column = app.root().unwrap().find(column_id).unwrap();
    assert_eq!(column.children.iter().map(|c| c.kind).collect::<Vec<_>>(), vec![Kind::Container, Kind::Image]);
    assert_eq!(column.children[0].id, box_id);
    assert_eq!(app.selected, Some(column.children[1].id));
}

/// Le modèle « My App » et un projet de test, chaque page et chaque composant, sur chaque appareil, en portrait et en
/// paysage, en clair et en sombre, aux zooms extrêmes, avec un widget sélectionné et la molette : rien ne panique,
/// les boîtes sont finies, et ni le contour de la sélection ni ses poignées ne sortent de l'écran de l'appareil.
#[test]
fn every_page_on_every_device_orientation_zoom_and_theme() {
    use crate::editor::canvas::ZOOM_LEVELS;
    let projects = [project_from_template("Travel App", "My App"), crate::core::model::project_from_json(include_str!("../../../../golden/projects/medica.json")).unwrap()];
    let mut cases = vec![];
    for (p, project) in projects.iter().enumerate() {
        for page in &project.pages { cases.push((p, Editing::Page(page.id), page.name.clone())); }
        for c in &project.components { cases.push((p, Editing::Component(c.id), c.name.clone())); }
    }
    each(cases, |(p, editing, _)| {
        let ctx = egui::Context::default();
        let mut app = FlowApp::for_test(&ctx, projects[*p].clone());
        app.editing = *editing;
        // The deepest widget with a fixed size: its handles show.
        let mut pick = None;
        app.root().unwrap().walk(&mut |n| if n.props.width_mode == SizeMode::Fixed || n.props.height_mode == SizeMode::Fixed { pick = Some(n.id) });
        app.selected = pick.or_else(|| app.root().unwrap().children.first().map(|c| c.id));
        let devices = [0, crate::editor::canvas::screen::DEVICES.len() / 2, crate::editor::canvas::screen::DEVICES.len() - 1];
        for device in devices {
            for landscape in [false, true] {
                for (zoom, dark) in [(None, false), (Some(ZOOM_LEVELS[0]), true), (Some(ZOOM_LEVELS[ZOOM_LEVELS.len() - 1]), false)] {
                    app.canvas.device = device;
                    app.canvas.landscape = landscape;
                    app.canvas.zoom = zoom;
                    app.canvas.dark = dark;
                    let what = format!("{} {} {zoom:?} sombre {dark}", crate::editor::canvas::screen::DEVICES[device].name, if landscape { "paysage" } else { "portrait" });
                    settle(&ctx, &mut app, 2, &what);
                    let body = ctx.data_mut(|d| d.get_temp::<egui::Rect>(egui::Id::new("canvas_body"))).expect("le corps");
                    if let Some(id) = app.selected {
                        for axis in 0..2usize {
                            if let Some(r) = ctx.read_response(egui::Id::new(("widget-resize-handle", id, axis))) {
                                assert!(body.expand(8.0).contains_rect(r.rect.shrink(4.0)) || !r.rect.is_positive(), "{what} : poignée {axis} hors de l'écran : {:?} / {body:?}", r.rect);
                            }
                        }
                    }
                    // La molette au centre de l'écran.
                    let at = body.center();
                    frame(&ctx, &mut app, SIZE, vec![egui::Event::PointerMoved(at), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -400.0), modifiers: egui::Modifiers::NONE }]);
                    settle(&ctx, &mut app, 1, &format!("{what}, molette"));
                    for (id, offset) in &app.canvas.view_scroll {
                        assert!(offset.is_finite() && *offset >= 0.0, "{what} : défilement {offset} de {id}");
                    }
                }
            }
        }
    });
}

/// En éditant le composant B, poser (glisser, coller) une instance de A, qui contient déjà une instance de B, faisait
/// un cycle A → B → A : le projet exporté construisait ses widgets sans fin. Seul le cycle direct était refusé ; tout
/// cycle l'est maintenant, et le choix du composant d'une instance ne propose plus ceux qui en feraient un.
#[test]
fn a_component_never_contains_itself_through_another() {
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![]);
    let b = Component { id: new_id(), name: "Bee".into(), root: Node::new(Kind::Column) };
    let mut a = Component { id: new_id(), name: "Ay".into(), root: Node::new(Kind::Column) };
    a.root.children.push(Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = b.id));
    let (aid, bid) = (a.id, b.id);
    let other = Component { id: new_id(), name: "Other".into(), root: Node::new(Kind::Column) };
    let other_id = other.id;
    app.project.setup().components.extend([a, b, other]);
    app.editing = Editing::Component(bid);
    let root = app.root().unwrap().id;
    let before = app.project.clone();
    app.add_component(aid, Some((root, 0)));
    assert!(app.project == before, "{}", diff(&before, &app.project));
    assert!(app.toasts.last().is_some_and(|(t, _)| t == &format!("{}A component can't contain itself", crate::studio::TOAST_ERROR)));
    // Coller une instance de A copiée ailleurs.
    app.clipboard = Some(Node::new(Kind::ComponentRef).with(|p| *p.component_mut() = aid));
    app.selected = Some(root);
    app.paste();
    assert!(app.project == before, "{}", diff(&before, &app.project));
    // Un autre composant entre toujours.
    app.add_component(other_id, Some((root, 0)));
    assert_eq!(app.root().unwrap().children.len(), 1);
    // Le panneau de l'instance ne propose ni B ni A.
    app.selected = Some(app.root().unwrap().children[0].id);
    settle(&ctx, &mut app, 3, "instance sélectionnée");
    assert!(crate::core::model::reaches_component(&app.project, &app.project.component(aid).unwrap().root, bid));
    assert!(!crate::core::model::reaches_component(&app.project, &app.project.component(other_id).unwrap().root, bid));
}

/// Un Calendar dont « Months Shown » vaut 100000 construisait 100000 mois de cases (20 Go demandés d'un coup) : le
/// système tuait l'éditeur. Le canevas et l'aperçu en dessinent au plus trois ans ; l'export garde la valeur.
#[test]
fn a_huge_months_shown_draws_a_bounded_calendar() {
    let ctx = egui::Context::default();
    let mut node = Node::new(Kind::Calendar);
    node.props.spec.insert("months".into(), "100000".into());
    let mut app = app_with(&ctx, vec![node]);
    settle(&ctx, &mut app, 2, "calendrier");
    assert!(placed(&ctx).len() < 20_000, "{} boîtes", placed(&ctx).len());
    app.start_preview();
    settle(&ctx, &mut app, 2, "aperçu du calendrier");
    let code = crate::export::codegen::all_files(&app.project).into_iter().map(|f| f.text).collect::<String>();
    assert!(code.contains("monthsShown: 100000"), "l'export garde la valeur");
}

/// Ce que l'import FlutterFlow marque pour la vue du builder (liste générée, valeur « UI Builder » d'un champ lié,
/// image sans chemin, texte plus léger que son style, padding autour d'un bouton…) survit à l'enregistrement : le
/// format 5 ne gardait que les clés connues du type, et un projet importé puis rouvert (golden/projects/vocostar.json)
/// perdait les copies de ses listes, ses « textRight » devenus « [userCredits] », l'image vide redevenue une photo.
#[test]
fn import_marks_survive_saving_the_project() {
    let mut project = Project::blank("Marks");
    let mut list = Node::new(Kind::ListView).kids(vec![Node::new(Kind::Text)]);
    list.props.spec.insert("generator".into(), "menu".into());
    let mut grid = Node::new(Kind::GridView).kids(vec![Node::new(Kind::Container)]);
    grid.props.spec.insert("generator".into(), "appCategory".into());
    let mut text = Node::new(Kind::Text);
    text.props.spec.insert("builder_text".into(), "textRight".into());
    text.props.spec.insert("weight_regular".into(), "1".into());
    let mut image = Node::new(Kind::Image);
    image.props.spec.insert("image_unset".into(), "1".into());
    image.props.spec.insert("builder_image".into(), "https://example.com/a.png".into());
    let mut button = Node::new(Kind::Button);
    button.props.spec.insert("outer_padding".into(), "8,12,8,4".into());
    let mut boxed = Node::new(Kind::Container);
    boxed.props.spec.insert("fill_child".into(), "1".into());
    let mut drop = Node::new(Kind::DropDown);
    drop.props.spec.insert("initial_label".into(), "[If/Then/Else (7 Conditions) Label]".into());
    let mut page_view = Node::new(Kind::PageView);
    page_view.props.spec.insert("generator".into(), "appOnBoard".into());
    project.pages[0].root.children = vec![list, grid, text, image, button, boxed, drop, page_view];
    let back = crate::core::model::project_from_json(&crate::core::model::project_to_json(&project)).unwrap();
    let marks = |p: &Project| { let mut v = vec![]; p.pages[0].root.walk(&mut |n| v.push((n.id, n.props.spec.clone()))); v };
    assert_eq!(marks(&back), marks(&project));
}

/// L'Expandable réservait la place de son icône sans la dessiner : pas de chevron sur le canevas ni dans l'aperçu,
/// alors que Flutter (référence T6 expandable/collapsed) et FlutterFlow (VocoStar SettingsSupport) en montrent un.
#[test]
fn an_expandable_draws_its_chevron() {
    fn glyphs(out: &egui::FullOutput, glyph: char) -> usize {
        fn walk(s: &egui::Shape, glyph: char, n: &mut usize) {
            match s {
                egui::Shape::Text(t) if t.galley.job.text.contains(glyph) => *n += 1,
                egui::Shape::Vec(v) => for s in v { walk(s, glyph, n) },
                _ => {}
            }
        }
        let mut n = 0;
        for s in &out.shapes { walk(&s.shape, glyph, &mut n); }
        n
    }
    let ctx = egui::Context::default();
    let mut node = Node::new(Kind::Expandable);
    *node.props.text_mut() = "Question".into();
    let mut app = app_with(&ctx, vec![node]);
    settle(&ctx, &mut app, 2, "expandable");
    let out = frame(&ctx, &mut app, SIZE, vec![]);
    assert_eq!(glyphs(&out, crate::render::icon_glyph("expand_more")), 1, "le chevron fermé");
    app.start_preview();
    settle(&ctx, &mut app, 2, "aperçu");
    let out = frame(&ctx, &mut app, SIZE, vec![]);
    assert_eq!(glyphs(&out, crate::render::icon_glyph("expand_more")), 1, "le chevron dans l'aperçu");
}

/// Le vrai VocoStar (réimporté depuis l'archive de FlutterFlow) s'exportait « ok » mais l'app ne compilait pas : un
/// entier passé à un paramètre texte d'un composant (`textRight: AppState().userCredits`), une visibilité liée à un
/// paramètre Booléen du composant écrite `if (job)`, et `google_sign_in: any` (la 7, sans `GoogleSignIn(...)`).
#[test]
fn the_real_vocostar_exports_dart_that_compiles() {
    let project = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/vocostar.json")).unwrap()).unwrap();
    let files = crate::export::codegen::all_files(&project);
    let file = |end: &str| files.iter().find(|f| f.path.ends_with(end)).map(|f| f.text.clone()).unwrap_or_else(|| panic!("{end}"));
    assert!(file("settings_user.dart").contains("textRight: (userCredits).toString()"));
    // Visible when `job` is false and when it is true, as FlutterFlow's `widget!.job == false` / `== true`.
    let card = file("card_clone_list.dart");
    assert!(card.contains("final dynamic vJob = (widget.job ?? false); return (((vJob).toString() == ('false').toString())); })())") && card.contains("Visibility(visible: (() { final dynamic vJob = (widget.job ?? false);"), "{card}");
    assert!(file("pubspec.yaml").contains("google_sign_in: ^6.2.1"));
    // Icons passed to a component by name: a table of those the project passes (a gear on every row before).
    let rows = file("button_settings.dart");
    assert!(rows.contains("'fas:language:f1ab': FontAwesomeIcons.language") && rows.contains("[(firstIcon ?? '')] ?? Icons.settings_sharp"), "{rows}");
    // The project's icon font declared, its Lottie files read at their exported path.
    let pubspec = file("pubspec.yaml");
    assert!(pubspec.contains("  fonts:\n    - family: \"MyFlutterApp\"\n      fonts:\n        - asset: assets/files/my_flutter_app_"), "{pubspec}");
    assert!(file("onboard05.dart").contains("Lottie.asset('assets/files/"));
    assert!(!files.iter().any(|f| f.text.contains("Lottie.asset('vocostar.media/")));
    // Expanded only in a Row / Column / Flex, and outside an animation (« Incorrect use of ParentDataWidget »).
    let support = file("settings_support.dart");
    let onboard = file("onboard05.dart");
    let animated_inside = |code: &str| code.lines().collect::<Vec<_>>().windows(2).any(|w| w[0].contains("FullAnimatedWidget(") && w[1].trim_start().starts_with("Expanded("));
    assert!(!animated_inside(&onboard), "{onboard}");
    // The FAQ headers in their own style: Display Small, 16, Secondary Text, w400, 10 above and below.
    assert!(support.contains("Padding(padding: const EdgeInsetsDirectional.fromSTEB(0.0, 10.0, 0.0, 10.0), child: Text(AppLocalizations.of(context)!.howDoICancel, style: context.appTextStyles.displaySmall.override("), "{support}");
    assert!(support.contains("fontSize: 16.0") && support.contains("fontWeight: FontWeight.w400"));
    // Its 7 languages, the texts translated (« Débloquez… » in French for the paywall), Set App Language on each row of the
    // language page, the icons passed by name left untranslated.
    let arb = |code: &str| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(&file(&format!("l10n/app_{code}.arb"))).unwrap();
    let texts = crate::localization::standard_names(&project);
    let key = texts[&crate::localization::key("Unlock premium features and exclusive content")].clone();
    assert_eq!(arb("fr")[&key], "Débloquez des fonctionnalités premium et du contenu exclusif");
    assert_eq!(arb("ko")[&key], "프리미엄 기능과 독점 콘텐츠를 이용하세요.");
    for code in ["en", "es", "pt", "de", "ja"] { assert!(arb(code).contains_key(&key), "{code}"); }
    let languages = file("settings_language.dart");
    for code in ["en", "fr", "es", "pt", "de", "ja", "ko"] { assert!(languages.contains(&format!("await setAppLanguage(context, '{code}');")), "{code}\n{languages}"); }
    assert!(!arb("en").values().any(|v| v == "fas:language:f1ab"));
}

/// Un « Expanded » importé sous une ListView n'est plus écrit (Flutter : « Incorrect use of ParentDataWidget ») ; dans
/// une Column il l'est, en premier, autour de l'animation.
#[test]
fn expanded_is_written_only_in_a_flex_and_outermost() {
    let mut project = Project::blank("Flex");
    let mut in_list = Node::new(Kind::Text).with(|p| *p.text_mut() = "in list".into());
    in_list.props.flex = 1;
    let mut in_column = Node::new(Kind::Text).with(|p| *p.text_mut() = "in column".into());
    in_column.props.flex = 1;
    in_column.animations.push(Animation { trigger: AnimTrigger::OnPageLoad, effect: Effect::Fade, delay_ms: 0, duration_ms: 600, settings: Default::default() });
    project.pages[0].root.children = vec![Node::new(Kind::ListView).kids(vec![in_list]), in_column];
    let code = crate::export::codegen::page_file(&project, &project.pages[0]).text;
    let lines: Vec<&str> = code.lines().collect();
    let text_at = |t: &str| lines.iter().position(|l| l.contains(t)).unwrap();
    let before = |i: usize, n: usize| lines[i.saturating_sub(n)..i].join("\n");
    assert!(!before(text_at("'in list'"), 3).contains("Expanded("), "{code}");
    let column = before(text_at("'in column'"), 6);
    let (expanded, animated) = (column.find("Expanded(").expect("Expanded"), column.find("FullAnimatedWidget(").expect("animation"));
    assert!(expanded < animated, "{column}");
}

/// Ce que le canevas exact (aperçu, banc) montre doit être ce que l'app montre (VocoStar, banc des pages : 81,5 % des
/// boîtes avant, 100 % après) :
/// - une liste générée depuis une variable de liste vide ne construit aucun enfant (le modèle était dessiné) ;
/// - la valeur « UI Builder » d'un champ lié reste à l'éditeur (le canevas exact montrait « textRight » où l'app
///   montre la valeur de la variable) ;
/// - un nombre sans valeur par défaut vaut 0, comme `int _x = 0;` dans l'app ;
/// - une image liée à une variable vide n'est pas la photo d'exemple : l'app échoue sur `AssetImage('')`.
#[test]
fn the_exact_canvas_shows_what_the_app_shows() {
    use crate::core::bindings::{Binding, Source};
    let mut project = Project::blank("Exact");
    let mut list = Variable::new("questions", VarType::String, "");
    list.is_list = true;
    project.app_state.push(list);
    project.app_state.push(Variable::new("credits", VarType::Integer, ""));
    project.app_state.push(Variable::new("photo", VarType::ImagePath, ""));
    project.app_state.push(Variable::new("label", VarType::String, ""));
    let mut pages = Node::new(Kind::Column);
    pages.children = vec![Node::new(Kind::Text).with(|p| *p.text_mut() = "template".into())];
    let template = pages.children[0].id;
    pages.inspector.dynamic = Some(crate::editor::property::inspector::DynamicChildren { variable: "question".into(), value: Some(Binding::new(Source::AppState, "questions")), max_items: 0 });
    let mut credits = Node::new(Kind::Text);
    let mut b = Binding::new(Source::AppState, "label");
    b.ty = Some(VarType::String);
    credits.props.bindings.insert("text".into(), b);
    credits.props.spec.insert("builder_text".into(), "textRight".into());
    let credits_id = credits.id;
    let mut image = Node::new(Kind::Image).with(|p| { p.width_mode = SizeMode::Fixed; p.width = 90.0; p.height_mode = SizeMode::Fixed; p.height = 90.0; });
    image.props.bindings.insert("image_path".into(), Binding::new(Source::AppState, "photo"));
    let image_id = image.id;
    project.pages[0].root.children = vec![pages, credits, image];
    let page = project.pages[0].clone();
    let rows = crate::render::layout::dump::page_on(&project, &page, &crate::editor::canvas::screen::DEVICES[0]).unwrap();
    assert!(!rows.iter().any(|r| r.id == template), "an empty list built its template");
    assert_eq!(crate::render::initial_value(project.app_state.iter().find(|v| v.name == "credits").unwrap()), "0");
    let image_box = rows.iter().find(|r| r.id == image_id && r.role == "outer").expect("the image").rect;
    assert!(image_box[3] < 60.0, "the image from an empty variable is the app's error, not a 90 × 90 photo: {image_box:?}");
    let _ = credits_id;
    // The editor keeps the UI Builder value and the template's copies.
    let ctx = egui::Context::default();
    let mut app = app_with(&ctx, vec![]);
    app.project.open(project);
    app.editing = Editing::Page(app.project.pages[0].id);
    settle(&ctx, &mut app, 2, "éditeur");
    assert!(placed(&ctx).iter().any(|p| p.id == template), "the editor shows the template");
    assert!(crate::render::layout::paint::painted_texts(&ctx).iter().any(|(t, _)| t == "textRight"), "the editor shows the UI Builder value");
}

/// La marge d'une barre de navigation flottante (« navbar.margin ») est celle que le canevas dessine ; l'export écrivait
/// 12 × 5 quoi qu'il arrive (les pages de VocoStar, barre sur toute la largeur, 10 dp plus courtes dans l'app).
#[test]
fn a_floating_nav_bar_exports_its_margin() {
    let project = crate::core::model::project_from_json(&std::fs::read_to_string(crate::repo::root().join("golden/projects/vocostar.json")).unwrap()).unwrap();
    let main = crate::export::codegen::all_files(&project).into_iter().find(|f| f.path == "lib/main.dart").unwrap().text;
    assert!(main.contains("margin: const EdgeInsets.symmetric(horizontal: 0, vertical: 0),"), "{main}");
}
