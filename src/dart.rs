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
    /// Written on one line: `Spacer(flex: 1),`, the child as its last argument (`child: Divider(…)`).
    pub one_line: bool,
    /// On one line, a space after the parenthesis: `VerticalDivider( thickness: 2.0, …)`, as the export has always
    /// written it.
    pub pad: bool,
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

    pub fn one_line(mut self) -> Call {
        self.one_line = true;
        self
    }

    pub fn pad(mut self) -> Call {
        self.pad = true;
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
        if self.one_line {
            out.push((ind, format!("{},", self.flat())));
            return;
        }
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

    /// The call on one line, without the comma after it; a child is written on the same line, whatever its layout.
    pub fn flat(&self) -> String {
        let mut parts = self.inline.clone();
        parts.extend(self.args.iter().map(|(name, value)| format!("{name}: {value}")));
        if let Some(Child::Inline(c) | Child::Line(c)) = &self.child {
            parts.push(format!("child: {}", c.flat()));
        }
        format!("{}({}{})", self.name, if self.pad { " " } else { "" }, parts.join(", "))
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

    #[test]
    fn one_line_calls() {
        assert_eq!(print(&Call::new("Spacer").one_line().arg("flex", "1")), "Spacer(flex: 1),\n");
        let divider = Call::new("Divider").one_line().arg("thickness", "2.0").arg("color", "c");
        let boxed = Call::new("SizedBox").one_line().arg("width", "8.0").child_inline(divider);
        assert_eq!(print(&boxed), "SizedBox(width: 8.0, child: Divider(thickness: 2.0, color: c)),\n");
        // A child keeps the line even when it isn't one_line itself; `pad` puts a space after the parenthesis.
        let padded = Call::new("SizedBox").one_line().inline("x").child_line(Call::new("VerticalDivider").pad().arg("thickness", "2.0"));
        assert_eq!(print(&padded), "SizedBox(x, child: VerticalDivider( thickness: 2.0)),\n");
        assert_eq!(Call::new("Row").pad().flat(), "Row( )");
    }
}
