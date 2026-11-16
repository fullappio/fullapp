//! Dart code as a tree (PLAN_MIGRATION.md, phase 3): a widget's code is built as calls with their arguments, then
//! printed in the generator's layout. Nothing reads generated text back to change it.

/// One constructor or function call: `name(inline…, args…, child)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call {
    pub name: String,
    /// Written on the first line, after the name: `Text('Hi',` or `Padding(padding: …, child:`.
    pub inline: Vec<String>,
    /// One per line: `textAlign: TextAlign.center,`.
    pub args: Vec<(String, String)>,
    pub child: Option<Child>,
    /// Imports the code needs (`package:auto_size_text/auto_size_text.dart`).
    pub imports: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Child {
    /// `Name(…, child:` then the child one level in.
    Inline(Box<Call>),
    /// A `child:` line after the arguments, then the child two levels in.
    Line(Box<Call>),
}

impl Call {
    pub fn new(name: &str) -> Call {
        Call { name: name.into(), ..Default::default() }
    }

    pub fn inline(mut self, code: impl Into<String>) -> Call {
        self.inline.push(code.into());
        self
    }

    pub fn arg(mut self, name: &str, value: impl Into<String>) -> Call {
        self.args.push((name.into(), value.into()));
        self
    }

    pub fn arg_if(self, on: bool, name: &str, value: impl FnOnce() -> String) -> Call {
        if on { self.arg(name, value()) } else { self }
    }

    pub fn child_inline(mut self, child: Call) -> Call {
        self.child = Some(Child::Inline(Box::new(child)));
        self
    }

    pub fn child_line(mut self, child: Call) -> Call {
        self.child = Some(Child::Line(Box::new(child)));
        self
    }

    pub fn import(mut self, path: &'static str) -> Call {
        self.imports.push(path);
        self
    }

    /// The named argument `name`, taken out of the call.
    pub fn take_arg(&mut self, name: &str) -> Option<String> {
        let i = self.args.iter().position(|(n, _)| n == name)?;
        Some(self.args.remove(i).1)
    }

    /// Every import of this call and the calls in it.
    pub fn all_imports(&self) -> Vec<&'static str> {
        let mut v = self.imports.clone();
        if let Some(Child::Inline(c) | Child::Line(c)) = &self.child {
            v.extend(c.all_imports());
        }
        v
    }

    /// The lines of the call, each with its indent level, as `Gen::line` writes them.
    pub fn lines(&self, ind: usize, out: &mut Vec<(usize, String)>) {
        let mut head = format!("{}({}", self.name, self.inline.join(", "));
        match &self.child {
            Some(Child::Inline(c)) => {
                head.push_str(if self.inline.is_empty() { "child:" } else { ", child:" });
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                c.lines(ind + 1, out);
            }
            Some(Child::Line(c)) => {
                if !self.inline.is_empty() { head.push(','); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                out.push((ind + 1, "child:".into()));
                c.lines(ind + 2, out);
            }
            None => {
                if !self.inline.is_empty() { head.push(','); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
            }
        }
        out.push((ind, "),".into()));
    }

    fn arg_lines(&self, ind: usize, out: &mut Vec<(usize, String)>) {
        for (name, value) in &self.args {
            out.push((ind, format!("{name}: {value},")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn print(c: &Call) -> String {
        let mut lines = vec![];
        c.lines(0, &mut lines);
        lines.iter().map(|(i, l)| format!("{}{l}\n", "  ".repeat(*i))).collect()
    }

    #[test]
    fn the_three_layouts_of_the_generator() {
        let text = Call::new("Text").inline("'Hi'").arg("maxLines", "2");
        assert_eq!(print(&text), "Text('Hi',\n  maxLines: 2,\n),\n");
        let area = Call::new("SelectionArea").child_inline(Call::new("Text").inline("'Hi'"));
        assert_eq!(print(&area), "SelectionArea(child:\n  Text('Hi',\n  ),\n),\n");
        let animated = Call::new("AnimatedDefaultTextStyle").arg("duration", "Duration(milliseconds: 600)").child_line(Call::new("Text").inline("'Hi'"));
        assert_eq!(print(&animated), "AnimatedDefaultTextStyle(\n  duration: Duration(milliseconds: 600),\n  child:\n    Text('Hi',\n    ),\n),\n");
    }
}
