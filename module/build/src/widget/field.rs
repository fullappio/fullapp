use crate::core::bindings::Input;
use crate::core::model::{Kind, Node, VarType, WidgetProps};

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub ty: VarType,
    pub default: &'static str,
    pub options: &'static [&'static str],
    pub written: &'static str,
    pub ff: Option<&'static str>,
}

pub const OWN: &str = "own";

impl Field {
    pub const fn new(key: &'static str, label: &'static str, ty: VarType, default: &'static str, options: &'static [&'static str], written: &'static str) -> Field {
        Field { key, label, ty, default, options, written, ff: None }
    }

    pub const fn own(key: &'static str, label: &'static str, ty: VarType, default: &'static str) -> Field {
        Field::new(key, label, ty, default, &[], OWN)
    }

    pub const fn with_ff(self, path: &'static str) -> Field {
        Field { ff: Some(path), ..self }
    }

    pub fn exported(&self) -> bool {
        self.written != OWN
    }

    pub fn input(&self, p: &WidgetProps) -> Option<Input> {
        read(p, self.key, self.ty)
    }

    pub fn value(&self, p: &WidgetProps) -> String {
        p.spec.get(self.key).cloned().unwrap_or_else(|| self.default.to_string())
    }

    pub fn on(&self, p: &WidgetProps) -> bool {
        self.value(p) == "true"
    }

    pub fn values(&self) -> impl Iterator<Item = &'static str> {
        self.options.iter().map(|o| o.split('|').next().unwrap_or(o))
    }
}

pub fn declared(kind: Kind) -> &'static [Field] {
    super::spec(kind).map_or(&[], |s| s.advanced)
}

pub fn find(kind: Kind, key: &str) -> Option<&'static Field> {
    declared(kind).iter().find(|f| f.key == key)
}

pub fn ty(kind: Kind, key: &str) -> VarType {
    find(kind, key).map_or(VarType::String, |f| f.ty)
}

pub type Spec = std::collections::BTreeMap<String, String>;

pub fn read_in(spec: &Spec, bindings: &crate::core::bindings::Bindings, key: &str, ty: VarType) -> Option<Input> {
    let variable = bindings.get(key).cloned().map(Box::new);
    if variable.is_none() && !spec.contains_key(key) {
        return None;
    }
    Some(Input { ty, value: spec.get(key).cloned().unwrap_or_default(), variable })
}

pub fn write_in(spec: &mut Spec, bindings: &mut crate::core::bindings::Bindings, key: &str, input: Input) {
    spec.insert(key.to_string(), input.value);
    match input.variable {
        Some(b) => { bindings.insert(key.to_string(), *b); }
        None => { bindings.remove(key); }
    }
}

pub fn remove_in(spec: &mut Spec, bindings: &mut crate::core::bindings::Bindings, key: &str) {
    spec.remove(key);
    bindings.remove(key);
}

pub fn read(p: &WidgetProps, key: &str, ty: VarType) -> Option<Input> {
    read_in(&p.spec, &p.bindings, key, ty)
}

pub fn write(p: &mut WidgetProps, key: &str, input: Input) {
    write_in(&mut p.spec, &mut p.bindings, key, input)
}

pub fn set_value(p: &mut WidgetProps, key: &str, value: impl Into<String>) {
    p.spec.insert(key.to_string(), value.into());
}

pub fn remove(p: &mut WidgetProps, key: &str) {
    remove_in(&mut p.spec, &mut p.bindings, key)
}

pub fn present(n: &Node) -> Vec<(&'static str, Input)> {
    declared(n.kind).iter().filter_map(|f| f.input(&n.props).map(|i| (f.key, i))).collect()
}

pub fn of(n: &Node) -> Fields<'_> {
    Fields { kind: n.kind, props: &n.props }
}

pub struct Fields<'a> {
    pub kind: Kind,
    pub props: &'a WidgetProps,
}

impl Fields<'_> {
    pub fn get(&self, key: &str) -> Option<Input> {
        read(self.props, key, ty(self.kind, key))
    }

    pub fn value(&self, key: &str) -> String {
        match find(self.kind, key) {
            Some(f) => f.value(self.props),
            None => self.props.spec.get(key).cloned().unwrap_or_default(),
        }
    }

    pub fn on(&self, key: &str) -> bool {
        self.value(key) == "true"
    }
}

pub struct FieldsMut<'a> {
    pub kind: Kind,
    pub spec: &'a mut Spec,
    pub bindings: &'a mut crate::core::bindings::Bindings,
}

impl<'a> FieldsMut<'a> {
    pub fn new(kind: Kind, props: &'a mut WidgetProps) -> FieldsMut<'a> {
        let WidgetProps { spec, bindings, .. } = props;
        FieldsMut { kind, spec, bindings }
    }

    pub fn get(&self, key: &str) -> Option<Input> {
        read_in(self.spec, self.bindings, key, ty(self.kind, key))
    }

    pub fn value(&self, key: &str) -> String {
        match find(self.kind, key) {
            Some(f) => self.spec.get(key).cloned().unwrap_or_else(|| f.default.to_string()),
            None => self.spec.get(key).cloned().unwrap_or_default(),
        }
    }

    pub fn on(&self, key: &str) -> bool {
        self.value(key) == "true"
    }

    pub fn insert(&mut self, key: &str, input: Input) {
        write_in(self.spec, self.bindings, key, input)
    }

    pub fn set_value(&mut self, key: &str, value: impl Into<String>) {
        self.spec.insert(key.to_string(), value.into());
    }

    pub fn remove(&mut self, key: &str) {
        remove_in(self.spec, self.bindings, key)
    }
}

pub fn of_mut(n: &mut Node) -> FieldsMut<'_> {
    FieldsMut::new(n.kind, &mut n.props)
}
