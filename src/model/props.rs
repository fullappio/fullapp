//! A widget's props (`Node::props`, docs/phase4/props_par_type.md, « Props par type en mémoire »).
//!
//! Two parts:
//! - the props every widget has (`widgets::COMMON_FIELDS`: size, padding, flex, visibility, bindings… and the `spec`
//!   table), plain fields read and written as `n.props.width`;
//! - the props of its kind, rangées par le registre (`widgets::own_fields`: a kind's registry props, spec rows, `stored`
//!   and what a new widget of the kind sets): typed values in a small store, only those that differ from their
//!   default (`Field`), read and written by typed accessors (`n.props.text()`, `n.props.text_mut()`, `n.props.button()`).
//!   An absent value reads as its default; a widget of another kind never has it (format 5).
//!
//! The catalog below (`widget_props!`) gives each stored field its file name, type, default and serde rule; the
//! file format is unchanged: a widget's props serialize to the same JSON object as the old common `Props` did, in the
//! same order, every field written (`storage` then keeps only the kind's own fields that differ from a new widget).

use super::*;
use serde::de::{Error as _, IgnoredAny, MapAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The catalog: `<tag> <name> <name_mut>: <type> = <default>, <serde>;` in the file's order.
/// Tags: `common` (a field of every widget), `copy` (a kind's value, read by copy), `inline` (a kind's value, read by
/// reference), `boxed` (a kind's group, read by reference, kept behind a box). Serde: `req` (required in a whole
/// widget's JSON, as before), `opt` (the default when missing), `skip_empty` (`opt`, not written when empty).
macro_rules! widget_props {
    (@split [$($c:tt)*] [$($o:tt)*] $all:tt) => { widget_props!(@emit [$($c)*] [$($o)*] $all); };
    (@split [$($c:tt)*] [$($o:tt)*] $all:tt common $n:ident $m:ident : $t:ty = $d:expr, $s:ident; $($rest:tt)*) => {
        widget_props!(@split [$($c)* {$n $t = $d}] [$($o)*] $all $($rest)*);
    };
    (@split [$($c:tt)*] [$($o:tt)*] $all:tt $tag:ident $n:ident $m:ident : $t:ty = $d:expr, $s:ident; $($rest:tt)*) => {
        widget_props!(@split [$($c)*] [$($o)* {$tag $n $t = $d}] $all $($rest)*);
    };
    (@emit [$({$cn:ident $ct:ty = $cd:expr})*] [$({$otag:ident $on:ident $ot:ty = $od:expr})*]
        [$($tag:ident $n:ident $m:ident : $t:ty = $d:expr, $s:ident;)*]) => {
        /// A widget's props: the common ones, then its kind's in `own` (module doc).
        #[derive(Clone)]
        pub struct WidgetProps {
            $(pub $cn: $ct,)*
            /// Its kind's values that differ from their default (an absent one reads as its default).
            own: Vec<Field>,
        }

        /// One stored value of a kind's props, named as the field it is.
        #[allow(non_camel_case_types)]
        #[derive(Clone, Debug)]
        enum Field {
            $($on(widget_props!(@store $otag $ot)),)*
        }

        impl Field {
            #[allow(dead_code)]
            fn name(&self) -> &'static str {
                match self { $(Field::$on(_) => stringify!($on),)* }
            }
            fn is_default(&self) -> bool {
                match self { $(Field::$on(v) => { let d: $ot = $od; widget_props!(@deref $otag v) == d })* }
            }
        }

        impl WidgetProps {
            $(widget_props!(@accessors $tag $n $m $t, $d);)*

            /// The names of the kind's values it stores (tests: only its kind's, `widgets::own_fields`).
            #[allow(dead_code)]
            pub fn stored_names(&self) -> Vec<&'static str> {
                self.own.iter().map(Field::name).collect()
            }

            /// Leaves out the stored values that are back to their default.
            pub fn compact(&mut self) {
                self.own.retain(|f| !f.is_default());
                self.own.shrink_to_fit();
            }
        }

        impl Default for WidgetProps {
            fn default() -> Self {
                WidgetProps { $($cn: $cd,)* own: Vec::new() }
            }
        }

        impl PartialEq for WidgetProps {
            fn eq(&self, other: &Self) -> bool {
                $(self.$cn == other.$cn &&)* $(self.$on() == other.$on() &&)* true
            }
        }

        impl std::fmt::Debug for WidgetProps {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut d = f.debug_struct("Props");
                $(widget_props!(@debug $tag d self $n);)*
                d.finish()
            }
        }

        impl Serialize for WidgetProps {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let mut st = s.serialize_struct("Props", FIELD_NAMES.len())?;
                $(widget_props!(@ser $tag $s st self $n);)*
                st.end()
            }
        }

        impl<'de> Deserialize<'de> for WidgetProps {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct V;
                impl<'de> Visitor<'de> for V {
                    type Value = WidgetProps;
                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str("struct Props")
                    }
                    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<WidgetProps, A::Error> {
                        let mut out = WidgetProps::default();
                        let mut seen: Vec<&'static str> = Vec::new();
                        while let Some(key) = map.next_key::<String>()? {
                            $(if key == stringify!($n) {
                                if seen.contains(&stringify!($n)) {
                                    return Err(A::Error::duplicate_field(stringify!($n)));
                                }
                                seen.push(stringify!($n));
                                widget_props!(@de $tag out map $n $m);
                                continue;
                            })*
                            map.next_value::<IgnoredAny>()?;
                        }
                        $(widget_props!(@required $s seen $n);)*
                        out.compact();
                        Ok(out)
                    }
                }
                d.deserialize_struct("Props", FIELD_NAMES, V)
            }
        }

        /// Every field's name, in the file's order.
        const FIELD_NAMES: &[&str] = &[$(stringify!($n)),*];
    };

    (@store boxed $t:ty) => { Box<$t> };
    (@store $tag:ident $t:ty) => { $t };
    (@deref boxed $v:ident) => { **$v };
    (@deref $tag:ident $v:ident) => { *$v };

    (@debug common $d:ident $self:ident $n:ident) => { $d.field(stringify!($n), &$self.$n) };
    (@debug $tag:ident $d:ident $self:ident $n:ident) => { $d.field(stringify!($n), &$self.$n()) };

    (@ser common skip_empty $st:ident $self:ident $n:ident) => {
        if $self.$n.is_empty() { $st.skip_field(stringify!($n))?; } else { $st.serialize_field(stringify!($n), &$self.$n)?; }
    };
    (@ser common $s:ident $st:ident $self:ident $n:ident) => { $st.serialize_field(stringify!($n), &$self.$n)? };
    (@ser $tag:ident $s:ident $st:ident $self:ident $n:ident) => { $st.serialize_field(stringify!($n), &$self.$n())? };

    (@de common $out:ident $map:ident $n:ident $m:ident) => { $out.$n = $map.next_value()? };
    (@de $tag:ident $out:ident $map:ident $n:ident $m:ident) => { *$out.$m() = $map.next_value()? };

    (@required req $seen:ident $n:ident) => {
        if !$seen.contains(&stringify!($n)) {
            return Err(A::Error::missing_field(stringify!($n)));
        }
    };
    (@required $s:ident $seen:ident $n:ident) => {};

    (@accessors common $n:ident $m:ident $t:ty, $d:expr) => {};
    (@accessors copy $n:ident $m:ident $t:ty, $d:expr) => {
        #[inline]
        pub fn $n(&self) -> $t {
            for f in &self.own {
                if let Field::$n(v) = f { return *v; }
            }
            $d
        }
        pub fn $m(&mut self) -> &mut $t {
            let i = match self.own.iter().position(|f| matches!(f, Field::$n(_))) {
                Some(i) => i,
                None => { self.own.push(Field::$n($d)); self.own.len() - 1 }
            };
            match &mut self.own[i] { Field::$n(v) => v, _ => unreachable!() }
        }
    };
    (@accessors inline $n:ident $m:ident $t:ty, $d:expr) => {
        #[inline]
        pub fn $n(&self) -> &$t {
            for f in &self.own {
                if let Field::$n(v) = f { return v; }
            }
            static DEFAULT: LazyLock<$t> = LazyLock::new(|| $d);
            &DEFAULT
        }
        pub fn $m(&mut self) -> &mut $t {
            let i = match self.own.iter().position(|f| matches!(f, Field::$n(_))) {
                Some(i) => i,
                None => { self.own.push(Field::$n($d)); self.own.len() - 1 }
            };
            match &mut self.own[i] { Field::$n(v) => v, _ => unreachable!() }
        }
    };
    (@accessors boxed $n:ident $m:ident $t:ty, $d:expr) => {
        #[inline]
        pub fn $n(&self) -> &$t {
            for f in &self.own {
                if let Field::$n(v) = f { return v; }
            }
            static DEFAULT: LazyLock<$t> = LazyLock::new(|| $d);
            &DEFAULT
        }
        pub fn $m(&mut self) -> &mut $t {
            let i = match self.own.iter().position(|f| matches!(f, Field::$n(_))) {
                Some(i) => i,
                None => { self.own.push(Field::$n(Box::new($d))); self.own.len() - 1 }
            };
            match &mut self.own[i] { Field::$n(v) => v, _ => unreachable!() }
        }
    };
    ($($all:tt)*) => { widget_props!(@split [] [] [$($all)*] $($all)*); };
}

widget_props! {
    common bindings bindings_mut: crate::bindings::Bindings = BTreeMap::new(), skip_empty;
    // Named shared widget style; zero means independent styling.
    common widget_theme widget_theme_mut: u64 = 0, opt;
    inline text text_mut: String = String::new(), req;
    inline style style_mut: String = "Body Medium".into(), req;
    inline color color_mut: ColorRef = ColorRef::None, req;
    inline fill fill_mut: ColorRef = ColorRef::None, req;
    inline border_color border_color_mut: ColorRef = ColorRef::None, req;
    copy border_width border_width_mut: f32 = 0.0, req;
    copy radius radius_mut: f32 = 0.0, req;
    copy elevation elevation_mut: f32 = 0.0, req;
    copy gradient gradient_mut: bool = false, req;
    inline gradient_to gradient_to_mut: ColorRef = ColorRef::theme("Secondary"), req;
    common width_mode width_mode_mut: SizeMode = SizeMode::Auto, req;
    common width width_mut: f32 = 100.0, req;
    common height_mode height_mode_mut: SizeMode = SizeMode::Auto, req;
    common height height_mut: f32 = 100.0, req;
    common padding padding_mut: [f32; 4] = [0.0; 4], req;
    copy main_axis main_axis_mut: MainAxis = MainAxis::Start, req;
    copy cross_axis cross_axis_mut: CrossAxis = CrossAxis::Center, req;
    copy spacing spacing_mut: f32 = 0.0, req;
    copy align align_mut: Align9 = Align9::CENTER, req;
    copy text_align text_align_mut: TextAlignment = TextAlignment::Start, req;
    copy font_size font_size_mut: f32 = 0.0, req;
    copy bold bold_mut: bool = false, req;
    inline icon icon_mut: String = "star".into(), req;
    copy icon_size icon_size_mut: f32 = 24.0, req;
    copy image_seed image_seed_mut: u32 = 1, req;
    // Empty keeps the existing sample placeholder. Otherwise a local asset or HTTP(S) URL.
    inline image_path image_path_mut: String = String::new(), opt;
    copy image_fit image_fit_mut: ImageFit = ImageFit::Cover, opt;
    inline hint hint_mut: String = String::new(), req;
    inline label label_mut: String = String::new(), req;
    inline options options_mut: Vec<String> = Vec::new(), req;
    copy value value_mut: f32 = 0.0, req;
    copy min min_mut: f32 = 0.0, req;
    copy max max_mut: f32 = 1.0, req;
    copy checked checked_mut: bool = false, req;
    copy obscure obscure_mut: bool = false, req;
    copy columns columns_mut: u32 = 2, req;
    copy aspect aspect_mut: f32 = 1.0, req;
    common flex flex_mut: u32 = 0, req;
    // Flexible instead of Expanded when the widget takes a share of its row or column.
    common flexible flexible_mut: bool = false, opt;
    // The Button's text and style settings beyond the shared ones.
    boxed button button_mut: ButtonExtras = ButtonExtras::default(), opt;
    // The Container's settings beyond the shared ones.
    boxed container container_mut: ContainerExtras = ContainerExtras::default(), opt;
    copy max_lines max_lines_mut: u32 = 0, req;
    common visible visible_mut: bool = true, req;
    common visible_if visible_if_mut: String = String::new(), req;
    common responsive_visibility responsive_visibility_mut: crate::responsive::Visibility = Default::default(), opt;
    common opacity opacity_mut: crate::opacity::Opacity = Default::default(), opt;
    common show_in_builder show_in_builder_mut: bool = true, opt;
    copy circular circular_mut: bool = false, req;
    copy component component_mut: u64 = 0, req;
    inline custom_name custom_name_mut: String = String::new(), opt;
    // Original custom widget inspector defaults to an explicit size wrapper.
    copy enforce_custom_widget_dimensions enforce_custom_widget_dimensions_mut: bool = true, opt;
    inline custom_args custom_args_mut: BTreeMap<String, String> = BTreeMap::new(), opt;
    // Count controller: amount added or removed per tap (template default stepSize = 1).
    copy step step_mut: f32 = 1.0, opt;
    // Count controller: stop at min/max (the template's optional minimum/maximum).
    copy limit limit_mut: bool = false, opt;
    // Flex "Is Horizontal"; the default proto (FFFlex(), 0xee5540) is vertical.
    copy flex_horizontal flex_horizontal_mut: bool = false, opt;
    // Signature "Pen Stroke Width"; zero or less draws at 2.0 (FFSignatureClass 0xb8ca74).
    copy pen_stroke_width pen_stroke_width_mut: f32 = 0.0, opt;
    // Signature "Export Background Color"; the default proto uses white (0xeead3c).
    inline export_background export_background_mut: ColorRef = super::white_color(), opt;
    // Text style "italic" / "underline" (_createFFText 0xeea46c sets them on the RichText span).
    copy italic italic_mut: bool = false, opt;
    copy underline underline_mut: bool = false, opt;
    // TabBar settings (FFTabBar); only TabBar nodes use them.
    boxed tab_bar tab_bar_mut: TabBarSettings = TabBarSettings::default(), opt;
    // Tab "Align Horizontally": the icon sits left of the label instead of above it (0xe23714).
    copy icon_inline icon_inline_mut: bool = false, opt;
    // Paginated Data Table settings (FFPaginatedDataTable); only those nodes use them.
    boxed data_table data_table_mut: DataTableSettings = DataTableSettings::default(), opt;
    // Shader Wrapper / Shader Fill settings (FFShaderProperties); only those nodes use them.
    boxed shader shader_mut: crate::shaders::ShaderSettings = Default::default(), opt;
    // DataTableHeader "Sortable" (FFDataTableHeaderClass 0xd07194).
    copy sortable sortable_mut: bool = false, opt;
    // Text "Selectable" (FFTextClass.internalPropertyEditors 0xe28730).
    copy selectable selectable_mut: bool = false, opt;
    // Text "Animate Changes" (FFTextStyleAnimation): duration in ms (600 when switched on, 0xe29fb8) and the curve.
    boxed text_animation text_animation_mut: Option<TextAnimation> = None, opt;
    // Text "Gradient" (FFTextGradient) and "Auto Size" with "Min Font Size" (TextProperties 0x24bb58c).
    boxed text_gradient text_gradient_mut: Option<TextGradient> = None, opt;
    copy auto_size auto_size_mut: bool = false, opt;
    copy min_font_size min_font_size_mut: Option<f32> = None, opt;
    // "Text Overflow Replacement" (FFText_OverflowReplacement); None is Unset.
    copy text_overflow text_overflow_mut: Option<TextOverflowMode> = None, opt;
    // Text Field "Toggle Hide Password Icon": the eye icon that shows or hides a password.
    copy password_toggle password_toggle_mut: bool = false, opt;
    // Its "Allow Keyboard Traversal" (FFTextField.passwordIconAllowKeyboardTraversal 0x480dfc); unset counts as on.
    copy password_icon_traversal password_icon_traversal_mut: bool = true, opt;
    // Slidable List Tile subtitle text style (LABEL_MEDIUM in its default proto 0xee7280).
    inline subtitle_style subtitle_style_mut: String = super::label_medium(), opt;
    // PageView settings (FFPageView); only PageView nodes use them.
    boxed page_view page_view_mut: PageViewSettings = PageViewSettings::default(), opt;
    // Carousel settings (FFCarousel); only Carousel nodes use them.
    boxed carousel carousel_mut: CarouselSettings = CarouselSettings::default(), opt;
    // Column / Row / Flex scrolling (FFColumn scrollable, primary, scrollPhysics).
    boxed scroll scroll_mut: ScrollSettings = ScrollSettings::default(), opt;
    // ListView reordering and Start at End (FFListView); only ListView nodes use them.
    boxed list_view list_view_mut: ListViewSettings = ListViewSettings::default(), opt;
    boxed text_field text_field_mut: TextFieldExtras = TextFieldExtras::default(), opt;
    boxed chips chips_mut: ChipsExtras = ChipsExtras::default(), opt;
    boxed form form_mut: FormExtras = FormExtras::default(), opt;
    // Switch / Checkbox list tiles (round13/swlt, checkboxlisttile).
    boxed list_tile list_tile_mut: ListTileExtras = ListTileExtras::default(), opt;
    // The specialised widgets' settings (widget_specs.rs), as text by key.
    common spec spec_mut: BTreeMap<String, String> = BTreeMap::new(), skip_empty;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The top-level keys of a JSON object, in the order they are written.
    fn keys_in_order(text: &str) -> Vec<String> {
        struct Keys;
        impl<'de> Visitor<'de> for Keys {
            type Value = Vec<String>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Vec<String>, A::Error> {
                let mut out = vec![];
                while let Some(k) = map.next_key::<String>()? {
                    map.next_value::<IgnoredAny>()?;
                    out.push(k);
                }
                Ok(out)
            }
        }
        serde::Deserializer::deserialize_map(&mut serde_json::Deserializer::from_str(text), Keys).unwrap()
    }

    fn widgets_of_test_projects() -> Vec<Node> {
        fn walk(n: &Node, out: &mut Vec<Node>) {
            out.push(n.clone());
            n.children.iter().for_each(|c| walk(c, out));
        }
        let mut out: Vec<Node> = crate::widgets::ALL.iter().map(|s| Node::new(s.kind)).collect();
        for dir in ["golden/projects", "golden/format2", "golden/format3", "golden/format4", "golden/format5"] {
            let Ok(entries) = std::fs::read_dir(dir) else { continue };
            for f in entries.flatten().map(|e| e.path()).filter(|f| f.extension().is_some_and(|x| x == "json")) {
                let Ok(p) = crate::model::project_from_json(&std::fs::read_to_string(&f).unwrap()) else { continue };
                p.pages.iter().map(|pg| &pg.root).chain(p.components.iter().map(|c| &c.root)).for_each(|r| walk(r, &mut out));
            }
        }
        out
    }

    /// A widget's props are written as the old common `Props` wrote them: every field, in the catalog's order (the
    /// bindings and the spec table only when not empty), and read back as the same props.
    #[test]
    fn props_write_every_field_in_order_and_read_back() {
        for n in widgets_of_test_projects() {
            let text = serde_json::to_string(&n.props).unwrap();
            let expected: Vec<&str> = FIELD_NAMES.iter().copied()
                .filter(|k| !(*k == "bindings" && n.props.bindings.is_empty() || *k == "spec" && n.props.spec.is_empty())).collect();
            assert_eq!(keys_in_order(&text), expected, "{:?} #{}", n.kind, n.id);
            let back: WidgetProps = serde_json::from_str(&text).unwrap();
            assert!(back == n.props, "{:?} #{}", n.kind, n.id);
            assert_eq!(format!("{back:?}"), format!("{:?}", n.props));
        }
    }

    /// Read from a file (or new), a widget stores only its kind's values that differ from their defaults.
    #[test]
    fn widgets_store_only_values_that_differ_from_their_defaults() {
        let default = serde_json::to_value(WidgetProps::default()).unwrap();
        for n in widgets_of_test_projects() {
            let props = serde_json::to_value(&n.props).unwrap();
            for name in n.props.stored_names() {
                assert_ne!(props[name], default[name], "{:?} #{} stores {name} at its default", n.kind, n.id);
            }
            let read: WidgetProps = serde_json::from_value(props.clone()).unwrap();
            let stored = |p: &WidgetProps| { let mut v = p.stored_names(); v.sort(); v };
            let common = |k: &str| k == "spec" || crate::widgets::COMMON_FIELDS.contains(&k);
            let mut differing: Vec<&str> = FIELD_NAMES.iter().copied().filter(|k| !common(k) && props[*k] != default[*k]).collect();
            differing.sort();
            assert_eq!(stored(&read), differing, "{:?} #{}", n.kind, n.id);
        }
    }

    /// An absent value reads as its default; written, it is stored; set back to its default, `compact` leaves it out.
    #[test]
    fn absent_values_read_as_their_defaults() {
        let mut p = WidgetProps::default();
        assert_eq!((p.style().as_str(), p.icon().as_str(), p.max(), p.columns(), p.password_icon_traversal()), ("Body Medium", "star", 1.0, 2, true));
        assert_eq!(*p.export_background(), ColorRef::Custom([255, 255, 255, 255]));
        assert!(p.stored_names().is_empty());
        *p.text_mut() = "Hello".into();
        p.button_mut().font_weight = 700;
        *p.font_size_mut() = 0.0;
        assert_eq!(p.stored_names(), ["text", "button", "font_size"]);
        assert_eq!((p.text().as_str(), p.button().font_weight), ("Hello", 700));
        p.button_mut().font_weight = ButtonExtras::default().font_weight;
        p.compact();
        assert_eq!(p.stored_names(), ["text"]);
        assert!(p == serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap());
    }

    /// Reading keeps the old struct's rules: a whole widget's JSON must give its required fields, a field given twice
    /// is refused, an unknown one is left out.
    #[test]
    fn reading_keeps_the_rules_of_the_old_struct() {
        let mut v = serde_json::to_value(WidgetProps::default()).unwrap();
        v.as_object_mut().unwrap().remove("text");
        let e = serde_json::from_value::<WidgetProps>(v.clone()).unwrap_err().to_string();
        assert!(e.contains("missing field `text`"), "{e}");
        v["text"] = json!("a");
        v["unknown"] = json!(1);
        v.as_object_mut().unwrap().remove("custom_name");
        let p: WidgetProps = serde_json::from_value(v).unwrap();
        assert_eq!((p.text().as_str(), p.custom_name().as_str()), ("a", ""));
        let text = serde_json::to_string(&p).unwrap();
        let twice = text.replacen("\"text\":\"a\"", "\"text\":\"a\",\"text\":\"b\"", 1);
        let e = serde_json::from_str::<WidgetProps>(&twice).unwrap_err().to_string();
        assert!(e.contains("duplicate field `text`"), "{e}");
        let e = serde_json::from_value::<WidgetProps>(json!("a")).unwrap_err().to_string();
        assert!(e.contains("expected struct Props"), "{e}");
    }
}
