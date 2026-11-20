//! Passage d'un cadre Design à une page Build. L'appelant installe la page et le thème ensemble.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use fullapp_design::{layout, model as design, theme as design_theme};

use crate::bindings::Input;
use crate::codegen::camel;
use crate::model::{
    new_id, Align9, ColorRef, CrossAxis, Kind, MainAxis, Node, Page, Project, SizeMode,
    TextAlignment, TextOverflowMode, TextStyleDef, Theme, ThemeColor, VarType, WidgetProps,
};
use design::{Kind as DesignKind, Size};

type Rgba = [u8; 4];

/// Réserve des identifiants Build neufs. Le filtre couvre aussi un projet construit en mémoire
/// dont les identifiants n'ont pas encore été enregistrés auprès de l'allocateur.
pub(crate) fn convert(
    project: &Project,
    design: &design::Design,
    frame_id: u64,
) -> Result<(Page, Theme, Vec<String>), String> {
    let frame = design
        .frame(frame_id)
        .ok_or_else(|| format!("Cadre Design introuvable (#{frame_id})."))?;
    if frame.pending {
        return Err(format!(
            "Le cadre « {} » est encore en cours de génération.",
            frame.name
        ));
    }
    if !(frame.w.is_finite() && frame.h.is_finite() && frame.w > 0.0 && frame.h > 0.0) {
        return Err(format!(
            "Dimensions invalides pour le cadre « {} ».",
            frame.name
        ));
    }

    let name = crate::document_names::unique(project, &frame.name, "PageDesign", true);
    let mut page = Page::new(&name);
    page.set_safe_area_enabled(false);
    let mut imported = ThemeImport::new(&project.theme, &design.theme);
    if name != frame.name {
        imported.warn(format!(
            "Cadre « {} » importé sous « {name} » pour le nom et la route Build.",
            frame.name
        ));
    }
    page.background = imported.color("background", [255; 4]);
    if !project.theme.dark_mode_supported {
        imported.warn("Le projet Build a le mode sombre désactivé. Les valeurs sombres importées restent dans le thème.");
    }

    let expanded = layout::expand(&frame.root, &design.components);
    diagnose_slots(&frame.root, &expanded, &mut imported);

    let mut occupied = HashSet::new();
    for (id, root) in project
        .pages
        .iter()
        .map(|p| (p.id, &p.root))
        .chain(project.components.iter().map(|c| (c.id, &c.root)))
    {
        occupied.insert(id);
        root.walk(&mut |n| {
            occupied.insert(n.id);
        });
    }
    occupied.extend(project.theme.widgets.iter().map(|style| style.id));

    // Design place toujours la racine dans la boîte du cadre. La taille de cette boîte relève
    // de l'appelant. Le contexte egui local mesure uniquement les variantes qui exigent une taille.
    let ctx = egui::Context::default();
    ctx.set_fonts(measurement_fonts());
    // Les polices distantes gardent leur nom à l'export. Les mesurer dans ce contexte
    // isolé déclencherait leur téléchargement, donc on mesure avec le repli embarqué.
    let mut measurement_theme = design.theme.clone();
    for role in design_theme::FontRole::ALL {
        *measurement_theme.font_mut(role) = "Inter".into();
    }
    let mut measures = BTreeMap::new();
    let _ = ctx.run(Default::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let cx = layout::Cx {
            painter: &painter,
            theme: &measurement_theme,
        };
        for item in layout::layout(&expanded, egui::vec2(frame.w, frame.h), &cx) {
            measures.insert(std::ptr::from_ref(item.node), item.rect.size());
        }
    });
    let mut converter = Converter {
        design,
        imported,
        measures,
        occupied,
    };
    page.id = converter.id(page.id);
    page.root = converter.node(&expanded, (Size::Fill, Size::Fill), false, &mut Vec::new());
    Ok((
        page,
        converter.imported.build,
        converter.imported.diagnostics,
    ))
}

// Les mesures de secours de Design utilisent les coupes Inter fournies avec le module.
fn measurement_fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let fallbacks = fonts.families[&egui::FontFamily::Proportional].clone();
    for (name, bytes) in [
        (
            "design:design-400",
            &include_bytes!("../modules/design/assets/fonts/Inter-Regular.ttf")[..],
        ),
        (
            "design:design-500",
            &include_bytes!("../modules/design/assets/fonts/Inter-Medium.ttf")[..],
        ),
        (
            "design:design-600",
            &include_bytes!("../modules/design/assets/fonts/Inter-SemiBold.ttf")[..],
        ),
        (
            "design:design-700",
            &include_bytes!("../modules/design/assets/fonts/Inter-Bold.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(bytes).into());
        let family = std::iter::once(name.to_owned())
            .chain(fallbacks.iter().cloned())
            .collect();
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), family);
    }
    fonts
}

/// Ajoute les couleurs et styles de texte Design au thème Build existant.
pub(crate) fn share_theme_to_build(
    build: &Theme,
    source: &design_theme::Theme,
) -> (Theme, Vec<String>) {
    let imported = ThemeImport::new(build, source);
    (imported.build, imported.diagnostics)
}

/// Applique les valeurs Build compatibles aux rôles Design. Conserve les données Design
/// spécifiques du thème fourni, dont les hauteurs de ligne et les échelles.

pub(crate) fn theme_for_design(source: &Theme) -> (fullapp_kit::SharedTheme, Vec<String>) {
    let mut diagnostics = Vec::new();
    let mut tokens = BTreeSet::new();
    let colors = source
        .colors
        .iter()
        .filter_map(|color| {
            let name = match color.name.as_str() {
                "Primary Background" => "background".into(),
                "Secondary Background" => "secondary_background".into(),
                other => design_key(other),
            };
            if name.is_empty() || !tokens.insert(name.clone()) {
                diagnostics.push(format!(
                    "Couleur Build « {} » sans nom Design distinct.",
                    color.name
                ));
                return None;
            }
            Some(fullapp_kit::SharedColor {
                name,
                light: color.light,
                dark: color.dark,
            })
        })
        .collect();
    tokens.clear();
    let text_styles = source
        .styles
        .iter()
        .filter_map(|style| {
            let name = design_key(&style.name);
            if name.is_empty() || !tokens.insert(name.clone()) {
                diagnostics.push(format!(
                    "Style Build « {} » sans nom Design distinct.",
                    style.name
                ));
                return None;
            }
            Some(fullapp_kit::SharedTextStyle {
                name,
                size: style.size,
                bold: style.bold,
                heading_font: style.heading_font,
            })
        })
        .collect();
    if !source.widgets.is_empty() {
        diagnostics.push(
            "Les styles de widgets Build n'ont pas d'équivalent dans le thème Design.".into(),
        );
    }
    (
        fullapp_kit::SharedTheme {
            body_font: source.body_font.clone(),
            heading_font: source.heading_font.clone(),
            colors,
            text_styles,
        },
        diagnostics,
    )
}

#[cfg(test)]
fn share_theme_to_design(
    source: &Theme,
    target: &design_theme::Theme,
) -> (design_theme::Theme, Vec<String>) {
    let (shared, diagnostics) = theme_for_design(source);
    (design_theme::apply_build_theme(target, shared), diagnostics)
}

fn design_key(name: &str) -> String {
    // Le camelCase et les noms composés Build doivent converger vers la même clé Design.
    crate::codegen::snake(&camel(name))
}

fn build_label(name: &str) -> String {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let (first, rest) = word.split_at(1);
            format!("{}{rest}", first.to_ascii_uppercase())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn color_label(token: &str) -> String {
    match token {
        "background" => "Primary Background".into(),
        "secondary_background" => "Secondary Background".into(),
        other => build_label(other),
    }
}

fn rgba(hex: &str) -> Option<Rgba> {
    let hex = hex.trim().trim_start_matches('#');
    // Préserve les canaux même pour les alpha faibles (Color32 prémultiplie).
    let v = u32::from_str_radix(hex, 16).ok()?;
    match hex.len() {
        3 => Some([
            ((v >> 8) & 15) as u8 * 17,
            ((v >> 4) & 15) as u8 * 17,
            (v & 15) as u8 * 17,
            255,
        ]),
        6 => Some([(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]),
        8 => Some([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, v as u8]),
        _ => None,
    }
}

fn design_color(theme: &design_theme::Theme, token: &str, dark: bool) -> Option<Rgba> {
    if token.starts_with('#') {
        return rgba(token);
    }
    if let Some((base, percent)) = token.split_once('/') {
        let mut color = design_color(theme, base, dark)?;
        let fraction = percent.trim().parse::<f32>().ok()?.clamp(0.0, 100.0) / 100.0;
        color[3] = (f32::from(color[3]) * fraction).round() as u8;
        return Some(color);
    }
    let palette = if dark { &theme.dark } else { &theme.light };
    palette
        .iter()
        .find(|(key, _)| key == token)
        .and_then(|(_, hex)| rgba(hex))
}

struct ThemeImport<'a> {
    source: &'a design_theme::Theme,
    build: Theme,
    styles: BTreeMap<String, String>,
    diagnostics: Vec<String>,
    seen: HashSet<String>,
}

impl<'a> ThemeImport<'a> {
    fn new(build: &Theme, source: &'a design_theme::Theme) -> Self {
        let mut import = Self {
            source,
            build: build.clone(),
            styles: BTreeMap::new(),
            diagnostics: Vec::new(),
            seen: HashSet::new(),
        };
        let keys: BTreeSet<_> = source
            .light
            .iter()
            .chain(&source.dark)
            .map(|(key, _)| key.as_str())
            .collect();
        for key in keys {
            import.color(key, [0; 4]);
        }
        for (key, _) in &source.text_styles {
            import.style(key, None);
        }
        import
    }

    fn warn(&mut self, message: impl Into<String>) {
        let message = message.into();
        if self.seen.insert(message.clone()) {
            self.diagnostics.push(message);
        }
    }

    fn color(&mut self, token: &str, fallback: Rgba) -> ColorRef {
        if token.is_empty() {
            return ColorRef::None;
        }
        let light = design_color(self.source, token, false);
        if token.starts_with('#') {
            return match light {
                Some(color) => ColorRef::Custom(color),
                None => {
                    self.warn(format!(
                        "Couleur Design « {token} » invalide, remplacée par la couleur de repli."
                    ));
                    ColorRef::Custom(fallback)
                }
            };
        }
        let dark = design_color(self.source, token, true);
        if light.is_none() || dark.is_none() {
            self.warn(format!("Couleur Design « {token} » absente ou invalide dans au moins un mode (clair/sombre)."));
        }
        if light.is_none() && dark.is_none() {
            return ColorRef::Custom(fallback);
        }

        let candidate = ThemeColor {
            name: color_label(token),
            light: light.unwrap_or(fallback),
            dark: dark.unwrap_or(fallback),
        };
        if self.build.colors.contains(&candidate) {
            return ColorRef::Theme(candidate.name);
        }
        let base = prefixed(&candidate.name, "Couleur");
        for name in suffixed(&base) {
            let custom = ThemeColor {
                name: name.clone(),
                ..candidate.clone()
            };
            if self.build.colors.contains(&custom) {
                return ColorRef::Theme(name);
            }
            if self.member_available(&name, false) {
                self.build.colors.push(custom);
                return ColorRef::Theme(name);
            }
        }
        unreachable!()
    }

    fn style(&mut self, token: &str, synthetic: Option<design_theme::TextStyle>) -> String {
        if let Some(name) = self.styles.get(token) {
            return name.clone();
        }
        let value = synthetic.unwrap_or_else(|| self.source.text_style(token));
        if synthetic.is_none() && !self.source.text_styles.iter().any(|(key, _)| key == token) {
            self.warn(format!(
                "Style de texte Design « {token} » absent, remplacé par le style de repli Design."
            ));
        }
        let family = self.source.font_for(value.font);
        let heading = family == self.build.heading_font;
        let compatible_font = heading || family == self.build.body_font;
        let candidate = TextStyleDef {
            name: build_label(token),
            size: value.size,
            bold: value.weight >= 600,
            heading_font: heading,
        };
        if compatible_font && self.build.styles.contains(&candidate) {
            self.styles.insert(token.into(), candidate.name.clone());
            return candidate.name;
        }
        let base = prefixed(&candidate.name, "Texte");
        for name in suffixed(&base) {
            let custom = TextStyleDef {
                name: name.clone(),
                ..candidate.clone()
            };
            if self.build.styles.contains(&custom) || self.member_available(&name, true) {
                if !self.build.styles.contains(&custom) {
                    self.build.styles.push(custom);
                }
                if !compatible_font || !matches!(value.weight, 400 | 600) {
                    self.warn(format!(
                        "Style « {token} » : le thème Build propose deux polices et deux graisses de base. Les surcharges des widgets sont importées selon leur type."
                    ));
                }
                self.styles.insert(token.into(), name.clone());
                return name;
            }
        }
        unreachable!()
    }

    fn member_available(&self, name: &str, style: bool) -> bool {
        // Les deux extensions ont leurs champs propres. AppThemeNames expose en plus
        // les couleurs, les styles et les accesseurs *Family ensemble.
        let key = camel(name);
        let family = format!("{key}Family");
        !matches!(
            key.as_str(),
            "light"
                | "dark"
                | "copyWith"
                | "lerp"
                | "inColors"
                | "of"
                | "type"
                | "runtimeType"
                | "hashCode"
                | "toString"
                | "noSuchMethod"
        ) && !self
            .build
            .colors
            .iter()
            .map(|c| camel(&c.name))
            .any(|c| c == key || style && c == family)
            && !self
                .build
                .styles
                .iter()
                .map(|s| camel(&s.name))
                .any(|s| s == key || format!("{s}Family") == key || style && s == family)
    }
}

fn prefixed(label: &str, fallback: &str) -> String {
    format!("Design {}", if label.is_empty() { fallback } else { label })
}

fn suffixed(base: &str) -> impl Iterator<Item = String> + '_ {
    std::iter::once(base.to_owned()).chain((2..).map(move |i| format!("{base} {i}")))
}

fn describe(node: &design::Node) -> &str {
    if node.name.is_empty() {
        node.kind.name()
    } else {
        &node.name
    }
}

/// L'expansion conserve les ids du cadre et remet à zéro ceux des définitions. On peut
/// ainsi repérer les enfants fournis par le cadre qui ont été écartés par un slot absent.
fn diagnose_slots(source: &design::Node, expanded: &design::Node, imported: &mut ThemeImport<'_>) {
    let mut surviving = HashSet::new();
    expanded.walk_mut_ref(&mut |n| {
        surviving.insert(n.id);
    });
    source.walk_mut_ref(&mut |n| {
        if n.kind == DesignKind::Instance
            && n.children
                .iter()
                .any(|c| c.id != 0 && !surviving.contains(&c.id))
        {
            imported.warn(format!(
                "« {} » : du contenu de slot a été écarté pendant la résolution du composant.",
                describe(n)
            ));
        }
    });
}

struct Converter<'a> {
    design: &'a design::Design,
    imported: ThemeImport<'a>,
    measures: BTreeMap<*const design::Node, egui::Vec2>,
    occupied: HashSet<u64>,
}

impl Converter<'_> {
    fn id(&mut self, mut proposed: u64) -> u64 {
        while proposed == 0 || !self.occupied.insert(proposed) {
            proposed = new_id();
        }
        proposed
    }

    fn widget(&mut self, kind: Kind) -> Node {
        let mut result = Node::new(kind);
        result.id = self.id(result.id);
        result
    }

    fn box_widget(&mut self) -> Node {
        self.widget(Kind::Container).with(|p| {
            *p.fill_mut() = ColorRef::None;
            dimensions(p, (Size::Hug, Size::Hug));
        })
    }

    fn warn(&mut self, node: &design::Node, detail: impl std::fmt::Display) {
        self.imported
            .warn(format!("« {} » : {detail}", describe(node)));
    }

    fn instance(&mut self, node: &design::Node, active: &[u64]) -> bool {
        let id = node.props.component;
        let Some(component) = self.design.component(id) else {
            self.warn(node, format!("composant Design #{id} introuvable."));
            return false;
        };
        if node.children.is_empty() {
            let detail = if active.contains(&id) {
                format!(
                    "cycle de composants (« {} »), expansion arrêtée.",
                    component.name
                )
            } else {
                format!(
                    "limite d'expansion Design atteinte pour « {} ».",
                    component.name
                )
            };
            self.warn(node, detail);
            return false;
        }
        if node.props.variant.len() > component.axes.len()
            || component.axes.iter().enumerate().any(|(i, axis)| {
                node.props.variant.get(i).copied().unwrap_or(axis.default) >= axis.options.len()
            })
        {
            self.warn(
                node,
                format!("choix de variante invalide sur « {} ».", component.name),
            );
        }
        for binding in &component.bindings {
            if !matches!(
                binding.prop.as_str(),
                "text" | "icon" | "color" | "fill" | "visible"
            ) || !matches!(
                binding.mode.as_str(),
                "" | "direct" | "map" | "visibility_when_present"
            ) || component.root.find(binding.node).is_none()
            {
                self.warn(
                    node,
                    format!(
                        "liaison Design « {} → {} » sans correspondance.",
                        binding.param, binding.prop
                    ),
                );
            }
        }
        true
    }

    fn node(
        &mut self,
        source: &design::Node,
        size: (Size, Size),
        flex: bool,
        active: &mut Vec<u64>,
    ) -> Node {
        use DesignKind::*;
        let p = &source.props;
        let size = (clean_size(size.0), clean_size(size.1));
        let overlaid = matches!(source.kind, Container | Stack | Instance);
        let alignment = if overlaid {
            let alignment = Align9 {
                x: align9(p.align_x),
                y: align9(p.align_y),
            };
            if f32::from(alignment.x) != p.align_x || f32::from(alignment.y) != p.align_y {
                self.warn(
                    source,
                    "l'alignement continu a été ramené à la grille d'alignement Build.",
                );
            }
            alignment
        } else {
            Align9::CENTER
        };
        let kind = match source.kind {
            Container | Instance | Avatar | Badge | Chip => Kind::Container,
            Stack => Kind::Stack,
            Row => Kind::Row,
            Column => Kind::Column,
            Wrap if p.columns > 0 => Kind::GridView,
            Wrap => Kind::Wrap,
            Spacer if flex && p.margin == [0.0; 4] => Kind::Spacer,
            Spacer => Kind::Container,
            Text => Kind::Text,
            Button => Kind::Button,
            Icon => Kind::Icon,
            Image => Kind::Image,
            TextField => Kind::TextField,
            Switch => Kind::Switch,
            Checkbox => Kind::Checkbox,
            Slider => Kind::Slider,
            Divider => Kind::Divider,
            Progress => Kind::ProgressBar,
            LineChart | BarChart => Kind::Chart,
        };
        let mut node = self.widget(kind);
        let margin = p.margin.map(nonnegative);
        // Sur un axe fixe, Design réserve la marge à l'intérieur de la taille demandée.
        let inner_size = (
            inset_size(size.0, margin[0] + margin[2]),
            inset_size(size.1, margin[1] + margin[3]),
        );
        let mut box_size = inner_size;
        let has_decoration =
            !p.fill.is_empty() || p.border_width > 0.0 || p.radius > 0.0 || has_shadow(p) || p.clip;
        let layout_decoration =
            source.kind.is_layout() && kind != Kind::Container && has_decoration;
        let partial_button_border =
            source.kind == Button && p.border_width > 0.0 && !matches!(p.border_sides, 0 | 15);
        let icon_background = source.kind == Icon && !p.fill.is_empty();
        let mut needs_box = layout_decoration
            || partial_button_border
            || icon_background
            || p.clip && !matches!(kind, Kind::Container | Kind::Image);
        let overlay_leaf_children =
            !source.kind.is_layout() && source.kind != Instance && !source.children.is_empty();
        let can_expand = source.kind != Instance || self.instance(source, active);

        if source.name == "$slot" {
            self.warn(
                source,
                "emplacement de slot résiduel conservé sous forme de widget.",
            );
        }
        if source.kind == Instance && can_expand {
            active.push(p.component);
        }
        if can_expand && !overlay_leaf_children {
            node.children = source
                .children
                .iter()
                .map(|child| {
                    let (size, flex) = self.child_size(source, inner_size, child);
                    self.node(child, size, flex, active)
                })
                .collect();
        }
        if source.kind == Instance && can_expand {
            active.pop();
        }
        if overlay_leaf_children {
            self.warn(
                source,
                "les enfants de ce widget ont été conservés en superposition.",
            );
            needs_box = true;
        }

        match source.kind {
            Container | Instance | Stack => {
                *node.props.align_mut() = alignment;
                if kind == Kind::Container {
                    self.decorate(source, &mut node.props);
                    if node.children.len() > 1 {
                        let overlay = self
                            .widget(Kind::Stack)
                            .with(|p| *p.align_mut() = alignment)
                            .kids(std::mem::take(&mut node.children));
                        node.children.push(overlay);
                    }
                }
            }
            Row | Column => {
                let (main, cross) = axis_sizes(source.kind, inner_size);
                *node.props.main_axis_mut() = main_axis(p.main_align);
                // Flutter stretch force aussi les enfants de taille fixe. La conversion
                // applique Stretch aux enfants Hug et conserve Start au parent.
                *node.props.cross_axis_mut() = cross_axis(p.cross_align);
                *node.props.spacing_mut() = nonnegative(p.gap);
                if p.gap > 0.0
                    && matches!(
                        p.main_align,
                        design::MainAlign::SpaceAround | design::MainAlign::SpaceEvenly
                    )
                {
                    self.warn(
                        source,
                        "la répartition de l'espace libre peut différer avec l'espacement fixe.",
                    );
                }
                if main == Size::Hug || p.scroll {
                    node.inspector.widget_fields.insert(
                        "mainAxisSize".into(),
                        Input::literal(VarType::String, "min"),
                    );
                }
                node.props.scroll_mut().scrollable = p.scroll;
                // Une taille de ligne/colonne est une contrainte du parent dans Build.
                needs_box |= main != Size::Hug || cross != Size::Hug;
            }
            Wrap => {
                *node.props.spacing_mut() = nonnegative(p.gap);
                if kind == Kind::GridView {
                    *node.props.columns_mut() = p.columns;
                    *node.props.aspect_mut() = 1.0;
                    if !p.scroll {
                        node.inspector.widget_fields.insert(
                            "physics".into(),
                            Input::literal(VarType::String, "NeverScrollableScrollPhysics"),
                        );
                    }
                    if inner_size.0 == Size::Hug {
                        box_size.0 = self.measured(source, true).map_or(Size::Hug, Size::Fixed);
                        self.warn(source, "la grille demande une largeur bornée. La largeur du cadre de référence a été utilisée.");
                    }
                } else {
                    node.props.form_mut().run_spacing = nonnegative(p.gap);
                }
                needs_box |= box_size != (Size::Hug, Size::Hug);
            }
            Spacer if kind == Kind::Container => {
                *node.props.fill_mut() = ColorRef::None;
                box_size.0 = with_default(inner_size.0, 16.0);
                box_size.1 = with_default(inner_size.1, 16.0);
            }
            Spacer => {}
            Text => {
                self.text(source, &mut node.props, "primary_text", None);
                needs_box |= inner_size != (Size::Hug, Size::Hug);
            }
            Button => {
                self.text(source, &mut node.props, "on_primary", None);
                *node.props.fill_mut() = self.imported.color(&p.fill, [0; 4]);
                *node.props.radius_mut() = nonnegative(p.radius);
                if !partial_button_border {
                    *node.props.border_width_mut() = nonnegative(p.border_width);
                    *node.props.border_color_mut() = self.border(source);
                }
                if has_shadow(p) && !partial_button_border {
                    *node.props.elevation_mut() = self.elevation(source);
                }
                if p.max_lines > 0 {
                    self.warn(source, "le nombre maximal de lignes du libellé de bouton n'est pas configurable dans Build.");
                }
                if p.text_align != design::TextAlign::Left
                    && p.text_align != design::TextAlign::Center
                {
                    self.warn(source, "le bouton garde son libellé centré.");
                }
            }
            Badge | Chip | Avatar => {
                // Badge Build superpose un compteur à un enfant. Le Container et son Text
                // gardent le libellé et la décoration Design indépendamment éditables.
                self.decorate(source, &mut node.props);
                let mut label = self.widget(Kind::Text);
                if source.kind == Avatar {
                    let diameter = if p.font_size > 0.0 { p.font_size } else { 40.0 };
                    box_size.0 = with_default(box_size.0, diameter);
                    box_size.1 = with_default(box_size.1, diameter);
                    let diameter = self
                        .measured(source, true)
                        .unwrap_or(diameter)
                        .min(self.measured(source, false).unwrap_or(diameter));
                    if p.fill.is_empty() {
                        *node.props.fill_mut() = ColorRef::Custom([200, 200, 200, 255]);
                    }
                    self.text(
                        source,
                        &mut label.props,
                        "on_primary_container",
                        Some(diameter * 0.31),
                    );
                } else {
                    self.text(source, &mut label.props, "on_primary", None);
                }
                *label.props.text_align_mut() = TextAlignment::Center;
                node.children.push(label);
            }
            Icon => {
                *node.props.icon_mut() = self.icon(source, "star");
                *node.props.color_mut() = self.foreground(source, "primary_text");
                let natural = if p.font_size > 0.0 { p.font_size } else { 24.0 };
                let measured = self
                    .measured(source, true)
                    .unwrap_or(natural)
                    .min(self.measured(source, false).unwrap_or(natural));
                *node.props.icon_size_mut() = measured * 0.84;
                box_size.0 = with_default(box_size.0, natural);
                box_size.1 = with_default(box_size.1, natural);
                needs_box = true;
            }
            Image => {
                node.props.image_path_mut().clear();
                *node.props.image_seed_mut() = (source.id % 1000) as u32;
                *node.props.radius_mut() = nonnegative(p.radius);
                node.props.form_mut().error_image = true;
                box_size.0 = with_default(box_size.0, 160.0);
                box_size.1 = with_default(box_size.1, 120.0);
                self.warn(source, "aucun fichier image conservé par Design. Un widget Image éditable utilise l’image d’exemple de Build.");
            }
            TextField => {
                self.text_field(source, &mut node);
                box_size.0 = with_default(box_size.0, 240.0);
                box_size.1 = with_default(box_size.1, 48.0);
                needs_box |= box_size.1 != Size::Hug;
                self.warn(source, "la hauteur et la police du champ peuvent différer avec la décoration Material.");
            }
            Switch | Checkbox => {
                *node.props.checked_mut() = p.checked;
                let on = self.imported.color("on_primary", [255; 4]);
                let primary = self.imported.color("primary", [0, 0, 255, 255]);
                let form = node.props.form_mut();
                if source.kind == Switch {
                    form.platform_android = true;
                    form.active_track_color = primary;
                    form.inactive_track_color = self.imported.color("surface", [255; 4]);
                    form.inactive_thumb_color =
                        self.imported.color("secondary_text", [128, 128, 128, 255]);
                    *node.props.color_mut() = on;
                    box_size.0 = with_default(box_size.0, 52.0);
                    box_size.1 = with_default(box_size.1, 32.0);
                } else {
                    form.check_color = on;
                    form.check_border_color = self.imported.color("outline", [128, 128, 128, 255]);
                    form.check_radius = nonnegative(p.radius);
                    *node.props.color_mut() = primary;
                    box_size.0 = with_default(box_size.0, 22.0);
                    box_size.1 = with_default(box_size.1, 22.0);
                }
                needs_box = true;
                self.warn(
                    source,
                    "les dimensions et la forme du contrôle Material peuvent différer de Design.",
                );
            }
            Slider | Progress => {
                *node.props.value_mut() = unit(p.value, 0.0);
                *node.props.color_mut() = self.foreground(source, "primary");
                let track = self.imported.color("surface_variant", [192, 192, 192, 255]);
                box_size.0 = with_default(box_size.0, 200.0);
                if source.kind == Slider {
                    let form = node.props.form_mut();
                    form.platform_android = true;
                    form.inactive_color = track;
                    form.step = None;
                    form.show_value = false;
                    *node.props.min_mut() = 0.0;
                    *node.props.max_mut() = 1.0;
                    box_size.1 = with_default(box_size.1, 24.0);
                    needs_box = true;
                    self.warn(
                        source,
                        "le curseur Material a une piste et une poignée propres à Build.",
                    );
                } else {
                    *node.props.circular_mut() = false;
                    node.props.text_mut().clear();
                    *node.props.fill_mut() = track;
                    node.props.form_mut().animate = false;
                    needs_box |= matches!(box_size.0, Size::Fixed(_));
                    box_size.1 = with_default(box_size.1, 8.0);
                    if box_size.1 == Size::Fill {
                        box_size.1 = Size::Fixed(self.measured(source, false).unwrap_or(8.0));
                        self.warn(source, "l’épaisseur relative de la barre a été mesurée dans le cadre de référence.");
                    }
                }
            }
            Divider => {
                *node.props.color_mut() = if p.fill.is_empty() {
                    ColorRef::Custom([0, 0, 0, 25])
                } else {
                    self.imported.color(&p.fill, [0, 0, 0, 25])
                };
                box_size.0 = with_default(box_size.0, 100.0);
                let height = match box_size.1 {
                    Size::Fixed(h) => h,
                    Size::Hug => 1.0,
                    Size::Fill => self.measured(source, false).unwrap_or(1.0),
                };
                let thickness = if p.border_width > 0.0 {
                    p.border_width.max(0.5)
                } else {
                    height.max(1.0)
                };
                *node.props.border_width_mut() = thickness;
                if let Size::Fixed(w) = box_size.0 {
                    node.props.form_mut().line_width = Some(w);
                }
                // Le registre omet height lorsque les deux valeurs sont égales.
                node.props.height = if height == thickness {
                    height + 0.1
                } else {
                    height
                };
                needs_box |= box_size.1 == Size::Fill;
            }
            LineChart | BarChart => self.chart(source, &mut node.props, box_size),
        }

        if !matches!(source.kind, Divider | LineChart | BarChart) {
            dimensions(&mut node.props, box_size);
        }
        if (source.kind.is_layout() || source.kind == Instance) && !layout_decoration
            || matches!(source.kind, Badge | Chip | Button)
        {
            node.props.padding = p.padding.map(nonnegative);
            if kind == Kind::Container {
                self.adjust_border_padding(source, &mut node.props);
            }
        }
        if p.scroll && !matches!(source.kind, Row | Column) && kind != Kind::GridView {
            self.warn(
                source,
                "le défilement de ce type de couche n'a pas d'équivalent Build direct.",
            );
        }
        if needs_box {
            let mut outer = self.box_widget();
            dimensions(&mut outer.props, box_size);
            *outer.props.align_mut() = match source.kind {
                Row => Align9 {
                    x: 0,
                    y: cross_offset(p.cross_align),
                },
                Column => Align9 {
                    x: cross_offset(p.cross_align),
                    y: 0,
                },
                Wrap => Align9::TOP_LEFT,
                Text => Align9 {
                    x: match p.text_align {
                        design::TextAlign::Center => 0,
                        design::TextAlign::Right => 1,
                        _ => -1,
                    },
                    y: -1,
                },
                _ => Align9::CENTER,
            };
            if layout_decoration || partial_button_border || icon_background {
                self.decorate(source, &mut outer.props);
                if layout_decoration {
                    outer.props.padding = p.padding.map(nonnegative);
                }
                if partial_button_border {
                    *outer.props.fill_mut() = ColorRef::None;
                }
                self.adjust_border_padding(source, &mut outer.props);
            } else if p.clip {
                outer.props.container_mut().clip = true;
            }
            if matches!(kind, Kind::Button | Kind::Stack) {
                // La boîte intérieure prend la place allouée par le parent décoré.
                dimensions(
                    &mut node.props,
                    (fill_fixed(box_size.0), fill_fixed(box_size.1)),
                );
            } else if !matches!(
                kind,
                Kind::Chart | Kind::Divider | Kind::TextField | Kind::ProgressBar
            ) {
                dimensions(&mut node.props, (Size::Hug, Size::Hug));
            }
            if overlay_leaf_children {
                let mut stack = self
                    .widget(Kind::Stack)
                    .with(|p| *p.align_mut() = Align9::CENTER);
                stack.children.push(node);
                stack.children.extend(source.children.iter().map(|child| {
                    self.node(
                        child,
                        (child.props.width, child.props.height),
                        false,
                        active,
                    )
                }));
                node = stack;
            }
            outer.children.push(node);
            node = outer;
        }
        if kind == Kind::Container
            && !node.children.is_empty()
            && (box_size.0 == Size::Hug || box_size.1 == Size::Hug)
        {
            self.imported.warn("Un Container Build avec alignement peut occuper l'espace disponible sur un axe Hug. Les dimensions et l'alignement restent éditables.");
        }
        if margin != [0.0; 4] {
            let mut outer = self.box_widget();
            outer.props.padding = margin;
            // Sur l'axe Expanded, la marge est à l'intérieur de la contrainte serrée.
            dimensions(&mut outer.props, size);
            outer.children.push(node);
            node = outer;
        }
        node.name.clone_from(&source.name);
        node.props.visible = p.visible;
        node.props.opacity.value.value = unit(p.opacity, 1.0).to_string();
        if kind != Kind::Spacer {
            node.props.flex = u32::from(flex);
        }
        node.props.compact();
        node
    }

    fn measured(&self, node: &design::Node, horizontal: bool) -> Option<f32> {
        let size = self.measures.get(&std::ptr::from_ref(node))?;
        let value = if horizontal { size.x } else { size.y };
        value.is_finite().then_some(nonnegative(value))
    }

    fn child_size(
        &mut self,
        parent: &design::Node,
        parent_size: (Size, Size),
        child: &design::Node,
    ) -> ((Size, Size), bool) {
        let size = (child.props.width, child.props.height);
        match parent.kind {
            DesignKind::Row | DesignKind::Column => {
                let (main, cross) = axis_sizes(parent.kind, size);
                let (parent_main, parent_cross) = axis_sizes(parent.kind, parent_size);
                let (source_main, _) =
                    axis_sizes(parent.kind, (parent.props.width, parent.props.height));
                let flex = main == Size::Fill
                    && source_main != Size::Hug
                    && parent_main != Size::Hug
                    && !parent.props.scroll;
                let main = if flex { main } else { hug_fill(main) };
                if parent.props.scroll && axis_sizes(parent.kind, size).0 == Size::Fill {
                    self.warn(child, "Fill devient Hug sur l'axe défilant.");
                }
                let stretch = cross == Size::Fill
                    || cross == Size::Hug
                        && parent.props.cross_align == design::CrossAlign::Stretch;
                let cross = if stretch {
                    if parent_cross == Size::Hug {
                        self.warn(child, "le remplissage de l'axe transversal Hug utilise la mesure du cadre de référence.");
                        self.measured(child, parent.kind == DesignKind::Column)
                            .map_or(Size::Hug, Size::Fixed)
                    } else {
                        Size::Fill
                    }
                } else {
                    cross
                };
                (axis_sizes(parent.kind, (main, cross)), flex)
            }
            DesignKind::Wrap if parent.props.columns > 0 => ((Size::Hug, Size::Hug), false),
            DesignKind::Wrap => ((hug_fill(size.0), hug_fill(size.1)), false),
            _ => {
                let fit = |s, available| {
                    if available == Size::Hug {
                        hug_fill(s)
                    } else {
                        s
                    }
                };
                (
                    (fit(size.0, parent_size.0), fit(size.1, parent_size.1)),
                    false,
                )
            }
        }
    }

    fn foreground(&mut self, node: &design::Node, fallback: &str) -> ColorRef {
        let token = if node.props.color.is_empty() {
            fallback
        } else {
            &node.props.color
        };
        self.imported.color(token, [128, 128, 128, 255])
    }

    fn border(&mut self, node: &design::Node) -> ColorRef {
        if node.props.border_color.is_empty() {
            ColorRef::Custom([0, 0, 0, 30])
        } else {
            self.imported.color(&node.props.border_color, [0, 0, 0, 30])
        }
    }

    fn elevation(&mut self, node: &design::Node) -> f32 {
        let shadow = self.design.theme.shadow_def(&node.props.shadow);
        self.warn(
            node,
            format!(
                "l'ombre « {} » est approximée par une élévation Build.",
                node.props.shadow
            ),
        );
        nonnegative(shadow.dy).max(nonnegative(shadow.blur) / 3.0)
    }

    fn decorate(&mut self, source: &design::Node, props: &mut WidgetProps) {
        let p = &source.props;
        *props.fill_mut() = self.imported.color(&p.fill, [0; 4]);
        *props.radius_mut() = nonnegative(p.radius);
        *props.border_width_mut() = nonnegative(p.border_width);
        if p.border_width > 0.0 {
            *props.border_color_mut() = self.border(source);
        }
        let extras = props.container_mut();
        if p.border_sides != 0 {
            extras.border_sides = [2, 4, 8, 1].map(|side| p.border_sides & side != 0);
        }
        extras.clip = p.clip;
        if has_shadow(p) {
            *props.elevation_mut() = self.elevation(source);
        }
    }

    fn adjust_border_padding(&mut self, source: &design::Node, props: &mut WidgetProps) {
        // Flutter compte la bordure dans le padding. Design la peint sur la boîte.
        let width = props.border_width();
        if width == 0.0 {
            return;
        }
        let sides = props.container().border_sides;
        for (index, side) in [3, 0, 1, 2].into_iter().enumerate() {
            if sides[side] {
                if props.padding[index] < width {
                    self.warn(
                        source,
                        "la bordure intérieure Build réduit l’espace disponible pour les enfants.",
                    );
                }
                props.padding[index] = (props.padding[index] - width).max(0.0);
            }
        }
    }

    fn text(
        &mut self,
        source: &design::Node,
        props: &mut WidgetProps,
        fallback: &str,
        size_override: Option<f32>,
    ) {
        let p = &source.props;
        let theme = &self.design.theme;
        let (size, height, weight) = layout::text_size(source, theme);
        let (size, height, weight, family) = if let Some(size) = size_override {
            (size, 0.0, 500.0, theme.font_primary.as_str())
        } else {
            (size, height, weight, layout::text_family(source, theme))
        };
        let normalized_weight = dart_weight(weight);
        if f32::from(normalized_weight) != weight {
            self.warn(
                source,
                format!("graisse {weight} arrondie à {normalized_weight} pour Flutter."),
            );
        }
        let style_name = self.imported.style(&p.text_style, None);
        let base = self.imported.build.style(&style_name);
        let base_family = if base.heading_font {
            &self.imported.build.heading_font
        } else {
            &self.imported.build.body_font
        };
        let font_family = if family == base_family {
            String::new()
        } else {
            family.into()
        };
        *props.style_mut() = style_name;
        *props.text_mut() = p.text.clone();
        *props.color_mut() = self.foreground(source, fallback);
        if size != base.size {
            *props.font_size_mut() = nonnegative(size);
        }
        let button = props.button_mut();
        button.font_family = font_family;
        button.font_weight = if normalized_weight == 400 && !base.bold {
            0
        } else {
            normalized_weight
        };
        button.line_height = nonnegative(height);
        button.strikethrough = p.strike;
        if normalized_weight == 400 && base.bold {
            if source.kind == DesignKind::Button {
                // Button treats 400 as inherit, so assign a regular base style.
                let token = format!("{} regular", p.text_style);
                let regular = design_theme::TextStyle {
                    weight: 400,
                    ..theme.text_style(&p.text_style)
                };
                *props.style_mut() = self.imported.style(&token, Some(regular));
            } else {
                props.spec.insert("weight_regular".into(), "true".into());
            }
        }
        *props.italic_mut() = p.italic;
        *props.underline_mut() = p.underline;
        *props.text_align_mut() = match p.text_align {
            design::TextAlign::Left => TextAlignment::Start,
            design::TextAlign::Center => TextAlignment::Center,
            design::TextAlign::Right => TextAlignment::End,
            design::TextAlign::Justify => TextAlignment::Justify,
        };
        let overflow = match p.overflow.as_str() {
            "clip" => Some(TextOverflowMode::Clip),
            "ellipsis" => Some(TextOverflowMode::Ellipsis),
            "fade" => Some(TextOverflowMode::Fade),
            "" if p.max_lines > 0 => Some(TextOverflowMode::Ellipsis),
            "" => None,
            unknown => {
                self.warn(
                    source,
                    format!("mode de débordement « {unknown} » sans correspondance."),
                );
                None
            }
        };
        *props.text_overflow_mut() = overflow;
        if source.kind != DesignKind::Button {
            *props.max_lines_mut() = p.max_lines;
        }
    }

    fn icon(&mut self, source: &design::Node, fallback: &str) -> String {
        let name = &source.props.icon;
        if !name.is_empty() && crate::icon_picker::known(name) {
            return crate::icon_picker::canonical(name).into_owned();
        }
        let material = name
            .trim_end_matches("_rounded")
            .trim_end_matches("_outlined")
            .trim_end_matches("_sharp");
        let alternative = match material {
            "pill" => "medication",
            other => other,
        };
        let replacement = if !alternative.is_empty() && crate::icon_picker::known(alternative) {
            alternative
        } else {
            fallback
        };
        self.warn(
            source,
            format!(
                "icône « {name} » sans correspondance exacte, remplacée par « {replacement} »."
            ),
        );
        crate::icon_picker::canonical(replacement).into_owned()
    }

    fn text_field(&mut self, source: &design::Node, node: &mut Node) {
        let p = &source.props;
        let dst = &mut node.props;
        dst.label_mut().clear();
        *dst.hint_mut() = p.text.clone();
        *dst.radius_mut() = nonnegative(p.radius);
        *dst.border_width_mut() = if p.border_width > 0.0 {
            p.border_width
        } else {
            1.0
        };
        *dst.border_color_mut() = self.border(source);
        *dst.fill_mut() = if p.fill.is_empty() {
            ColorRef::Custom([240, 240, 240, 255])
        } else {
            self.imported.color(&p.fill, [240, 240, 240, 255])
        };
        *dst.icon_mut() = if p.icon.is_empty() || p.icon == "star" {
            String::new()
        } else {
            self.icon(source, "search")
        };
        dst.text_field_mut().content_padding = [14.0, 0.0, 14.0, 0.0];
        let color = self.foreground(source, "hint");
        let (size, _, weight) = layout::text_size(source, &self.design.theme);
        let style = self.imported.style(&p.text_style, None);
        let style_def = self.imported.build.style(&style);
        let expected_family = if style_def.heading_font {
            &self.imported.build.heading_font
        } else {
            &self.imported.build.body_font
        };
        if layout::text_family(source, &self.design.theme) != expected_family
            || dart_weight(weight) != if style_def.bold { 600 } else { 400 }
            || p.italic
            || p.underline
            || p.strike
            || p.line_height > 0.0
        {
            self.warn(source, "le style d'indication Build prend la taille et la couleur, avec la police et la graisse du style nommé.");
        }
        dst.spec.extend([
            ("hint.custom".into(), "true".into()),
            ("hint.style".into(), style.clone()),
            ("hint.size".into(), nonnegative(size).to_string()),
            (
                "hint.color".into(),
                crate::widget_specs::encode_color(&color),
            ),
        ]);
        *dst.style_mut() = style;
        if p.max_lines > 0 {
            node.inspector.widget_fields.insert(
                "maxLines".into(),
                Input::literal(VarType::Integer, p.max_lines.to_string()),
            );
        }
    }

    fn chart(&mut self, source: &design::Node, props: &mut WidgetProps, size: (Size, Size)) {
        let p = &source.props;
        let bar = source.kind == DesignKind::BarChart;
        let color = self.foreground(source, "primary");
        let values = p
            .values
            .iter()
            .filter(|v| v.is_finite())
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        if values.len() != p.values.len() {
            self.warn(source, "valeurs non finies retirées du graphique.");
        }
        let thickness = if bar {
            let width = self.measured(source, true).unwrap_or(200.0);
            width * 0.55 / (6.0 * values.len().max(1) as f32)
        } else if p.border_width > 0.0 {
            p.border_width
        } else {
            2.0
        };
        let fmt_dim = |s, default| match s {
            Size::Fill => "infinity".into(),
            Size::Hug => format!("{default}"),
            Size::Fixed(v) => v.to_string(),
        };
        props.spec.extend([
            ("type".into(), if bar { "Bar" } else { "Line" }.into()),
            ("values".into(), values.join(", ")),
            ("color".into(), crate::widget_specs::encode_color(&color)),
            ("curved".into(), p.curved.to_string()),
            ("dots".into(), p.checked.to_string()),
            ("fill_below".into(), (!bar && p.filled_chart).to_string()),
            ("background".into(), "#00000000".into()),
            ("thickness".into(), thickness.to_string()),
            ("w".into(), fmt_dim(size.0, 200.0)),
            ("h".into(), fmt_dim(size.1, 100.0)),
        ]);
        if !bar && p.filled_chart {
            let token = if p.color.is_empty() {
                "primary"
            } else {
                &p.color
            };
            let fill = match color {
                ColorRef::Custom(mut rgba) => {
                    rgba[3] = (f32::from(rgba[3]) * 0.18).round() as u8;
                    ColorRef::Custom(rgba)
                }
                _ => self
                    .imported
                    .color(&format!("{token}/18"), [128, 128, 128, 46]),
            };
            props
                .spec
                .insert("fill".into(), crate::widget_specs::encode_color(&fill));
        }
        if !bar && !p.text.trim().is_empty() {
            // Le widget Chart ne contient pas de libellés catégoriels par point.
            props.spec.insert("x_title".into(), p.text.clone());
            props.spec.insert("min_y".into(), "0".into());
            let maximum = p
                .values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .fold(0.0, f32::max);
            props
                .spec
                .insert("max_y".into(), (maximum * 1.25).max(0.001).to_string());
            self.warn(
                source,
                "les libellés du graphique ont été regroupés dans le titre de l’axe horizontal.",
            );
        }
        if bar {
            self.warn(source, "largeur des barres estimée au cadre de référence. Rayon et accent de la dernière barre suivent le style Build.");
        }
    }
}

fn nonnegative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn unit(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        fallback
    }
}

fn dart_weight(weight: f32) -> u16 {
    (weight / 100.0).round().clamp(1.0, 9.0) as u16 * 100
}

fn align9(value: f32) -> i8 {
    value.round().clamp(-1.0, 1.0) as i8
}

fn clean_size(size: Size) -> Size {
    if let Size::Fixed(value) = size {
        Size::Fixed(nonnegative(value))
    } else {
        size
    }
}

fn inset_size(size: Size, margin: f32) -> Size {
    match size {
        Size::Fixed(value) => Size::Fixed((value - margin).max(0.0)),
        _ => size,
    }
}

fn with_default(size: Size, natural: f32) -> Size {
    if size == Size::Hug {
        Size::Fixed(natural)
    } else {
        size
    }
}

fn fill_fixed(size: Size) -> Size {
    if matches!(size, Size::Fixed(_)) {
        Size::Fill
    } else {
        size
    }
}

fn hug_fill(size: Size) -> Size {
    if size == Size::Fill {
        Size::Hug
    } else {
        size
    }
}

fn axis_sizes(kind: DesignKind, size: (Size, Size)) -> (Size, Size) {
    if kind == DesignKind::Column {
        (size.1, size.0)
    } else {
        size
    }
}

fn dimensions(props: &mut WidgetProps, (width, height): (Size, Size)) {
    fn set(size: Size, mode: &mut SizeMode, value: &mut f32) {
        *mode = match size {
            Size::Hug => SizeMode::Auto,
            Size::Fill => SizeMode::Fill,
            Size::Fixed(v) => {
                *value = v;
                SizeMode::Fixed
            }
        };
    }
    set(width, &mut props.width_mode, &mut props.width);
    set(height, &mut props.height_mode, &mut props.height);
}

fn has_shadow(p: &design::Props) -> bool {
    !matches!(p.shadow.as_str(), "" | "none")
}

fn cross_axis(align: design::CrossAlign) -> CrossAxis {
    match align {
        design::CrossAlign::Start | design::CrossAlign::Stretch => CrossAxis::Start,
        design::CrossAlign::Center => CrossAxis::Center,
        design::CrossAlign::End => CrossAxis::End,
    }
}

fn cross_offset(align: design::CrossAlign) -> i8 {
    match cross_axis(align) {
        CrossAxis::Center => 0,
        CrossAxis::End => 1,
        _ => -1,
    }
}

fn main_axis(align: design::MainAlign) -> MainAxis {
    use design::MainAlign::*;
    match align {
        Start => MainAxis::Start,
        Center => MainAxis::Center,
        End => MainAxis::End,
        SpaceBetween => MainAxis::SpaceBetween,
        SpaceAround => MainAxis::SpaceAround,
        SpaceEvenly => MainAxis::SpaceEvenly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn design_with_frame(name: &str, root: design::Node) -> (design::Design, u64) {
        let mut design = design::Design::new("Import", design_theme::default_theme());
        let id = design.add_frame(design::Frame::new(name, design::DEFAULT_PHONE, root));
        (design, id)
    }

    #[test]
    fn names_routes_and_ids_remain_distinct_across_imports() {
        let mut project = Project::blank("Import");
        project.pages[0].name = "Patient_Record".into();
        project.pages[0].route = "/patientRecord2".into();
        let (design, id) = design_with_frame(
            "PatientRecord",
            design::Node::new(DesignKind::Column).child(design::Node::new(DesignKind::Text)),
        );
        let before = project.clone();
        let (first, theme, _) = convert(&project, &design, id).unwrap();
        assert_eq!(project, before);
        assert_eq!(first.name, "PatientRecord3");
        assert_eq!(first.route, "/patientRecord3");
        project.pages.push(first);
        project.theme = theme;
        let (second, _, _) = convert(&project, &design, id).unwrap();
        assert_eq!(second.name, "PatientRecord4");
        project.pages.push(second);
        assert!(crate::document_names::project_errors(&project).is_empty());
        let mut occupied = HashSet::new();
        for page in &project.pages {
            assert!(occupied.insert(page.id));
            page.root
                .walk(&mut |node| assert!(occupied.insert(node.id)));
        }
    }

    #[test]
    fn rejects_pending_and_missing_frames() {
        let project = Project::blank("Import");
        let (mut design, id) = design_with_frame("Attente", design::Node::new(DesignKind::Text));
        design.frames[0].pending = true;
        assert!(convert(&project, &design, id)
            .unwrap_err()
            .contains("génération"));
        assert!(convert(&project, &design, 0)
            .unwrap_err()
            .contains("introuvable"));
    }

    #[test]
    fn preserves_both_modes_without_overwriting_build_and_avoids_dart_collisions() {
        let mut project = Project::blank("Import");
        project.theme.colors.push(ThemeColor {
            name: "Design_Primary12".into(),
            light: [1; 4],
            dark: [2; 4],
        });
        let (mut design, id) = design_with_frame(
            "Couleurs",
            design::Node::new(DesignKind::Text).with(|p| p.color = "primary/12".into()),
        );
        design.theme.set_color("primary", false, "#11223380".into());
        design.theme.set_color("primary", true, "#445566".into());
        let (page, theme, _) = convert(&project, &design, id).unwrap();
        assert!(theme.colors.starts_with(&project.theme.colors));
        assert!(theme.styles.starts_with(&project.theme.styles));
        assert_eq!(theme.body_font, project.theme.body_font);
        assert_eq!(theme.heading_font, project.theme.heading_font);
        let mut text = None;
        page.root.walk(&mut |node| {
            if node.kind == Kind::Text {
                text = Some(node.props.color().clone());
            }
        });
        let Some(ColorRef::Theme(key)) = text else {
            panic!("couleur Design non liée")
        };
        assert_ne!(camel(&key), camel("Design_Primary12"));
        assert_eq!(theme.color(&key, false), [0x11, 0x22, 0x33, 15]);
        assert_eq!(theme.color(&key, true), [0x44, 0x55, 0x66, 31]);
        let (shared, _) = share_theme_to_build(&project.theme, &design.theme);
        assert!(theme.colors.starts_with(&shared.colors));

        let (shared_design, _) = share_theme_to_design(&project.theme, &design.theme);
        assert_eq!(
            design_color(&shared_design, "background", true),
            Some(project.theme.color("Primary Background", true))
        );
        assert_eq!(
            shared_design.text_style("body_medium").height,
            design.theme.text_style("body_medium").height
        );
    }

    #[test]
    fn flex_instance_variants_and_slots_are_editable_and_cycles_are_reported() {
        let slot = design::Node::new(DesignKind::Container).named("$slot");
        let text = design::Node::new(DesignKind::Text).with(|p| p.text = "défaut".into());
        let id = text.id;
        let props = text.props.clone();
        let component = design::Component {
            id: 10,
            name: "Carte".into(),
            root: design::Node::new(DesignKind::Row).child(text).child(slot),
            params: vec![],
            axes: vec![design::Axis {
                name: "État".into(),
                options: vec!["Premier".into(), "Second".into()],
                default: 0,
                toggle: false,
            }],
            overrides: vec![design::Override {
                axis: 0,
                option: 1,
                node: id,
                props: design::Props {
                    text: "variante".into(),
                    ..props
                },
            }],
            bindings: vec![],
        };
        let instance = design::Node::new(DesignKind::Instance)
            .with(|p| {
                p.component = 10;
                p.variant = vec![1];
                p.width = Size::Fill;
            })
            .child(design::Node::new(DesignKind::Text).with(|p| {
                p.text = "slot".into();
                p.visible = false;
            }));
        let cycle = design::Node::new(DesignKind::Instance).with(|p| p.component = 11);
        let missing = design::Node::new(DesignKind::Instance).with(|p| p.component = 99);
        let root = design::Node::new(DesignKind::Row)
            .child(instance)
            .child(cycle.clone())
            .child(missing);
        let (mut design, id) = design_with_frame("Composants", root);
        design.components.push(component);
        design.components.push(design::Component {
            id: 11,
            name: "Cycle".into(),
            root: cycle,
            params: vec![],
            axes: vec![],
            overrides: vec![],
            bindings: vec![],
        });
        let (page, _, diagnostics) = convert(&Project::blank("Import"), &design, id).unwrap();
        let mut labels = Vec::new();
        page.root.walk(&mut |node| {
            if node.kind == Kind::Text {
                labels.push((node.props.text().clone(), node.props.visible));
            }
            assert!(node.flows.is_empty());
        });
        assert_eq!(labels, [("variante".into(), true), ("slot".into(), false)]);
        assert!(page.root.any(&|n| n.props.flex == 1));
        assert!(diagnostics.iter().any(|d| d.contains("cycle")));
        assert!(diagnostics.iter().any(|d| d.contains("#99 introuvable")));
    }

    #[test]
    fn mediconnect_frames_convert_and_export_as_build_pages() {
        let design: design::Design = serde_json::from_str(include_str!(
            "../modules/design/data/mediconnect_design.json"
        ))
        .unwrap();
        let mut project = Project::blank("MediConnect");
        for frame in &design.frames {
            let (page, theme, diagnostics) = convert(&project, &design, frame.id).unwrap();
            assert!(
                page.root.any(&|node| node.kind == Kind::Text),
                "{}",
                frame.name
            );
            assert!(
                diagnostics
                    .iter()
                    .all(|d| !d.contains("introuvable") && !d.contains("limite d'expansion")),
                "{diagnostics:?}"
            );
            project.theme = theme;
            project.pages.push(page);
            let page = project.pages.last().unwrap();
            let dart = crate::codegen::page_file(&project, page);
            assert!(dart
                .text
                .contains(&format!("class {}", crate::codegen::pascal(&page.name))));
            assert!(dart.text.contains(&format!("routePath = '{}'", page.route)));
        }
        assert!(crate::document_names::project_errors(&project).is_empty());
        assert!(project
            .pages
            .iter()
            .any(|page| page.root.any(&|n| n.kind == Kind::Chart)));
    }
}
