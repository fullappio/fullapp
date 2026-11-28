#[derive(Clone, Debug, Default, PartialEq)]
pub struct Call {
    pub name: String,
    pub inline: Vec<String>,
    pub args: Vec<(String, Arg)>,
    pub child: Option<Child>,
    pub imports: Vec<&'static str>,
    pub one_line: bool,
    pub statement: Option<&'static str>,
    pub trailing_comma: bool,
    pub open: bool,
    pub pick: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Code(String),
    Call(Call),
    Lines(Block),
    List(Vec<Call>),
    Callback(String, Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Child {
    Inline(Box<Call>),
    Line(Box<Call>),
    Same(Box<Call>),
    SameJoined(Box<Call>),
    Lines(Block),
    Open(Box<Call>),
    Continued(Block, Box<Call>),
    Function(String, Block),
}

pub type Block = Vec<(Option<usize>, String)>;

pub fn block(text: &str, ind: usize) -> Block {
    text.split_terminator('\n')
        .map(|line| {
            let spaces = line.len() - line.trim_start_matches(' ').len();
            if spaces < 2 * ind {
                return (None, line.to_string());
            }
            let level = (spaces - 2 * ind) / 2;
            (Some(level), line[2 * (ind + level)..].to_string())
        })
        .collect()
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
        self.args.push((name.into(), Arg::Code(value.into())));
        self
    }

    pub fn arg_call(mut self, name: &str, value: Call) -> Call {
        self.args.push((name.into(), Arg::Call(value)));
        self
    }

    pub fn arg_list(mut self, name: &str, calls: Vec<Call>) -> Call {
        self.args.push((name.into(), Arg::List(calls)));
        self
    }

    pub fn arg_callback(mut self, name: &str, head: String, body: Vec<String>) -> Call {
        self.args.push((name.into(), Arg::Callback(head, body)));
        self
    }

    pub fn arg_block(mut self, lines: Block) -> Call {
        self.args.push((String::new(), Arg::Lines(lines)));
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

    pub fn child_same(mut self, child: Call) -> Call {
        self.child = Some(Child::Same(Box::new(child)));
        self
    }

    pub fn child_same_joined(mut self, child: Call) -> Call {
        self.child = Some(Child::SameJoined(Box::new(child)));
        self
    }

    pub fn child_open(mut self, child: Call) -> Call {
        self.child = Some(Child::Open(Box::new(child)));
        self
    }

    pub fn continued(mut self, lines: Block, child: Call) -> Call {
        self.child = Some(Child::Continued(lines, Box::new(child)));
        self
    }

    pub fn function(mut self, params: &str, body: Block) -> Call {
        self.child = Some(Child::Function(params.into(), body));
        self
    }

    pub fn statement(mut self, prefix: &'static str) -> Call {
        self.statement = Some(prefix);
        self
    }

    pub fn children(mut self, lines: Block) -> Call {
        self.child = Some(Child::Lines(lines));
        self
    }

    pub fn one_line(mut self) -> Call {
        self.one_line = true;
        self
    }

    pub fn trailing_comma(mut self) -> Call {
        self.trailing_comma = true;
        self
    }

    pub fn open(mut self) -> Call {
        self.open = true;
        self
    }

    pub fn picked(lines: Block, index: String) -> Call {
        Call { pick: Some(index), child: Some(Child::Lines(lines)), ..Default::default() }
    }

    pub fn import(mut self, path: &'static str) -> Call {
        self.imports.push(path);
        self
    }

    pub fn take_arg(&mut self, name: &str) -> Option<String> {
        let i = self.args.iter().position(|(n, _)| n == name)?;
        Some(match self.args.remove(i).1 {
            Arg::Code(code) => code,
            Arg::Call(c) => c.flat(),
            Arg::Lines(block) => flat_block(&block),
            Arg::List(calls) => flat_list(&calls),
            Arg::Callback(head, body) => flat_callback(&head, &body),
        })
    }

    pub fn all_imports(&self) -> Vec<&'static str> {
        let mut v = self.imports.clone();
        for (_, arg) in &self.args {
            match arg {
                Arg::Call(c) => v.extend(c.all_imports()),
                Arg::List(calls) => calls.iter().for_each(|c| v.extend(c.all_imports())),
                Arg::Code(_) | Arg::Lines(_) | Arg::Callback(..) => {}
            }
        }
        if let Some(Child::Inline(c) | Child::Line(c) | Child::Same(c) | Child::SameJoined(c) | Child::Open(c) | Child::Continued(_, c)) = &self.child {
            v.extend(c.all_imports());
        }
        v
    }

    pub fn lines(&self, ind: usize, out: &mut Vec<(usize, String)>) {
        let end = if self.statement.is_some() { ";" } else { "," };
        if let (Some(pick), Some(Child::Lines(block))) = (&self.pick, &self.child) {
            out.push((ind, format!("{}[", self.statement.unwrap_or_default())));
            for (level, line) in block {
                out.push((level.map_or(0, |l| ind + 1 + l), line.clone()));
            }
            out.push((ind, format!("][{pick}]{end}")));
            return;
        }
        if self.one_line {
            out.push((ind, format!("{}{}{end}", self.statement.unwrap_or_default(), self.flat())));
            return;
        }
        let mut head = format!("{}{}({}", self.statement.unwrap_or_default(), self.name, self.inline.join(", "));
        match &self.child {
            Some(Child::Inline(c)) => {
                head.push_str(if self.inline.is_empty() { "child:" } else { ", child:" });
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                c.lines(ind + 1, out);
            }
            Some(Child::Same(c)) => {
                if !self.open { head.push_str(if self.inline.is_empty() { "child:" } else { ", child:" }); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                c.lines(ind, out);
            }
            Some(Child::SameJoined(c)) => {
                head.push_str(if self.inline.is_empty() { "child:" } else { ", child:" });
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                let start = out.len();
                c.lines(ind, out);
                if out.len() > start {
                    if let Some((_, last)) = out.last_mut() {
                        *last = format!("{}){end}", last.trim_end_matches([',', ';']));
                    }
                }
                return;
            }
            Some(Child::Line(c)) => {
                if !self.inline.is_empty() { head.push(','); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                out.push((ind + 1, "child:".into()));
                c.lines(ind + 2, out);
            }
            Some(Child::Lines(block)) => {
                if !self.inline.is_empty() && !self.open { head.push(','); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                for (level, line) in block {
                    out.push((level.map_or(0, |l| ind + 1 + l), line.clone()));
                }
            }
            Some(Child::Open(c)) => {
                head.push_str(if self.inline.is_empty() { "child: " } else { ", child: " });
                let mut inner = vec![];
                c.lines(ind, &mut inner);
                if inner.len() == 1 {
                    out.push((ind, format!("{head}{}),", c.flat())));
                    return;
                }
                let last = inner.len() - 1;
                for (i, (level, line)) in inner.into_iter().enumerate() {
                    out.push(match i {
                        0 => (ind, format!("{head}{line}")),
                        i if i == last => (ind, format!("){line}")),
                        _ => (level, line),
                    });
                }
                return;
            }
            Some(Child::Continued(block, c)) => {
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
                for (level, line) in block {
                    out.push((level.map_or(0, |l| ind + 1 + l), line.clone()));
                }
                c.lines(ind, out);
            }
            Some(Child::Function(params, body)) => {
                if !self.inline.is_empty() { head.push_str(", "); }
                out.push((ind, format!("{head}{params} {{")));
                for (level, line) in body {
                    out.push((level.map_or(0, |l| ind + 1 + l), line.clone()));
                }
                out.push((ind, format!("}}){end}")));
                return;
            }
            None => {
                if !self.inline.is_empty() { head.push(','); }
                out.push((ind, head));
                self.arg_lines(ind + 1, out);
            }
        }
        out.push((ind, format!("){end}")));
    }

    pub fn flat(&self) -> String {
        if let (Some(pick), Some(Child::Lines(block))) = (&self.pick, &self.child) {
            return format!("[{}][{pick}]", flat_block(block));
        }
        let mut parts = self.inline.clone();
        parts.extend(self.args.iter().map(|(name, value)| match value {
            Arg::Code(code) => format!("{name}: {code}"),
            Arg::Call(c) => format!("{name}: {}", c.flat()),
            Arg::Lines(block) => flat_block(block),
            Arg::List(calls) => format!("{name}: {}", flat_list(calls)),
            Arg::Callback(head, body) => format!("{name}: {}", flat_callback(head, body)),
        }));
        match &self.child {
            Some(Child::Inline(c) | Child::Line(c) | Child::Same(c) | Child::SameJoined(c) | Child::Open(c)) => parts.push(format!("child: {}", c.flat())),
            Some(Child::Lines(block)) => parts.push(flat_block(block)),
            Some(Child::Continued(block, c)) => {
                let lines: Vec<&str> = block.iter().map(|(_, l)| l.trim()).collect();
                return format!("{}({} {} {})", self.name, parts.join(", "), lines.join(" "), c.flat());
            }
            Some(Child::Function(params, body)) => {
                let lines: Vec<&str> = body.iter().map(|(_, l)| l.trim()).collect();
                parts.push(format!("{params} {{ {} }}", lines.join(" ")));
            }
            None => {}
        }
        format!("{}({}{})", self.name, parts.join(", "), if self.trailing_comma && !parts.is_empty() { "," } else { "" })
    }

    fn arg_lines(&self, ind: usize, out: &mut Vec<(usize, String)>) {
        for (name, value) in &self.args {
            match value {
                Arg::Code(code) => out.push((ind, format!("{name}: {code},"))),
                Arg::Call(c) => {
                    let start = out.len();
                    c.lines(ind, out);
                    out[start].1 = format!("{name}: {}", out[start].1);
                }
                Arg::Lines(block) => {
                    for (level, line) in block {
                        out.push((level.map_or(0, |l| ind + l), line.clone()));
                    }
                }
                Arg::List(calls) => {
                    out.push((ind, format!("{name}: [")));
                    for c in calls {
                        c.lines(ind + 1, out);
                    }
                    out.push((ind, "],".into()));
                }
                Arg::Callback(head, body) => {
                    out.push((ind, format!("{name}: {head}")));
                    out.extend(body.iter().map(|line| (0, line.clone())));
                    out.push((0, "},".into()));
                }
            }
        }
    }
}

fn flat_block(block: &Block) -> String {
    block.iter().map(|(_, l)| l.trim()).collect::<Vec<_>>().join(" ").trim_end_matches(',').to_string()
}

fn flat_callback(head: &str, body: &[String]) -> String {
    format!("{head}\n{}}}", body.iter().map(|line| format!("{line}\n")).collect::<String>())
}

fn flat_list(calls: &[Call]) -> String {
    format!("[{}]", calls.iter().map(Call::flat).collect::<Vec<_>>().join(", "))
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
        let divided = Call::new("SizedBox").one_line().inline("x").child_line(Call::new("VerticalDivider").arg("thickness", "2.0"));
        assert_eq!(print(&divided), "SizedBox(x, child: VerticalDivider(thickness: 2.0)),\n");
    }

    #[test]
    fn a_call_as_an_argument_and_a_child_at_the_same_level() {
        let decoration = Call::new("BoxDecoration").arg("color", "c").import("x.dart");
        let boxed = Call::new("Container").arg("width", "8.0").arg_call("decoration", decoration).arg("padding", "p");
        assert_eq!(print(&boxed), "Container(\n  width: 8.0,\n  decoration: BoxDecoration(\n    color: c,\n  ),\n  padding: p,\n),\n");
        assert_eq!(boxed.flat(), "Container(width: 8.0, decoration: BoxDecoration(color: c), padding: p)");
        let safe = Call::new("SafeArea").inline("top: true").child_same(boxed.clone());
        assert_eq!(print(&safe), format!("SafeArea(top: true, child:\n{}),\n", print(&boxed)));
        assert_eq!(Call::new("SafeArea").child_same(Call::new("Container")).flat(), "SafeArea(child: Container())");
        assert_eq!(safe.all_imports(), vec!["x.dart"]);
    }

    #[test]
    fn an_open_first_line() {
        let builder = Call::new("Builder").inline("builder: (context) => ").open().children(vec![(Some(0), "child:".into()), (Some(1), "c,".into())]);
        assert_eq!(print(&builder), "Builder(builder: (context) => \n  child:\n    c,\n),\n");
        let focus = Call::new("Focus").inline("builder: (c) =>").open().child_same(Call::new("Tip").arg("a", "1"));
        assert_eq!(print(&focus), "Focus(builder: (c) =>\nTip(\n  a: 1,\n),\n),\n");
    }

    #[test]
    fn a_list_with_one_picked() {
        let branches = block("  A(),\n  const SizedBox(),\n", 1);
        let pick = Call::picked(branches, "flag ? 0 : 1".into());
        assert_eq!(print(&pick), "[\n  A(),\n  const SizedBox(),\n][flag ? 0 : 1],\n");
        assert_eq!(pick.flat(), "[A(), const SizedBox()][flag ? 0 : 1]");
    }

    #[test]
    fn a_comma_after_the_last_argument_on_one_line() {
        let radio = Call::new("Radio").one_line().trailing_comma().arg("options", "o").arg_callback("onChanged", "(val) async {".into(), vec!["go();".into()]).arg("last", "true");
        assert_eq!(print(&radio), "Radio(options: o, onChanged: (val) async {\ngo();\n}, last: true,),\n");
        assert_eq!(Call::new("Radio").trailing_comma().flat(), "Radio()");
    }

    #[test]
    fn a_callback_among_the_arguments() {
        let body = block("  onPressed: () async {\n    go();\nmargin();\n  },\n", 1);
        let toggle = Call::new("ToggleIcon").arg("value", "v").arg_block(body).arg("onIcon", "i");
        assert_eq!(print(&toggle), "ToggleIcon(\n  value: v,\n  onPressed: () async {\n    go();\nmargin();\n  },\n  onIcon: i,\n),\n");
        assert_eq!(toggle.flat(), "ToggleIcon(value: v, onPressed: () async { go(); margin(); }, onIcon: i)");
    }

    #[test]
    fn a_child_opened_on_the_first_line_and_a_line_continued() {
        let image = Call::new("Image.network").inline("'u'").inline("cacheWidth: 3").arg("width", "8.0").import("i.dart");
        let clip = Call::new("ClipRRect").inline("borderRadius: r").child_open(image.clone());
        assert_eq!(print(&clip), "ClipRRect(borderRadius: r, child: Image.network('u', cacheWidth: 3,\n  width: 8.0,\n)),\n");
        assert_eq!(clip.flat(), "ClipRRect(borderRadius: r, child: Image.network('u', cacheWidth: 3, width: 8.0))");
        assert_eq!(print(&Call::new("ClipRRect").child_open(Call::new("Spacer").one_line())), "ClipRRect(child: Spacer()),\n");
        let lines = vec![(Some(0), "x, fit: f)),".to_string()), (Some(0), "child:".to_string())];
        let ink = Call::new("InkWell").inline("splash: s").inline("onTap: () => go(child:").continued(lines, clip.clone());
        assert_eq!(print(&ink), format!("InkWell(splash: s, onTap: () => go(child:\n  x, fit: f)),\n  child:\n{}),\n", print(&clip)));
        assert_eq!(ink.flat(), "InkWell(splash: s, onTap: () => go(child: x, fit: f)), child: ClipRRect(borderRadius: r, child: Image.network('u', cacheWidth: 3, width: 8.0)))");
        assert_eq!(ink.all_imports(), vec!["i.dart"]);
    }

    #[test]
    fn a_list_a_function_and_statements() {
        let span = |t: &str| Call::new("TextSpan").arg("text", t).import("s.dart");
        let text = Call::new("TextSpan").arg_list("children", vec![span("a"), span("b")]).arg("style", "s");
        assert_eq!(print(&text), "TextSpan(\n  children: [\n    TextSpan(\n      text: a,\n    ),\n    TextSpan(\n      text: b,\n    ),\n  ],\n  style: s,\n),\n");
        assert_eq!(text.flat(), "TextSpan(children: [TextSpan(text: a), TextSpan(text: b)], style: s)");
        assert_eq!(text.all_imports(), vec!["s.dart", "s.dart"]);
        let rich = Call::new("RichText").arg("maxLines", "2").statement("final richText = ");
        assert_eq!(print(&rich), "final richText = RichText(\n  maxLines: 2,\n);\n");
        let body = block("  return x;\nmargin();\n", 1);
        let builder = Call::new("Builder").function("builder: (context)", body.clone());
        assert_eq!(print(&builder), "Builder(builder: (context) {\n  return x;\nmargin();\n}),\n");
        assert_eq!(builder.flat(), "Builder(builder: (context) { return x; margin(); })");
        assert_eq!(print(&Call::new("B").inline("key: k").function("builder: (c)", body).statement("return ")), "return B(key: k, builder: (c) {\n  return x;\nmargin();\n});\n");
    }

    #[test]
    fn a_callback_at_the_margin_and_a_child_closing_with_its_parent() {
        let body = vec!["go();".to_string(), "if (v) {".to_string(), "  stop();".to_string(), "}".to_string()];
        let check = Call::new("Checkbox").one_line().arg("value", "v").arg_callback("onChanged", "(v) async {".into(), body.clone()).arg("activeColor", "c");
        assert_eq!(print(&check), "Checkbox(value: v, onChanged: (v) async {\ngo();\nif (v) {\n  stop();\n}\n}, activeColor: c),\n");
        let tile = Call::new("CheckboxListTile").arg("value", "v").arg_callback("onChanged", "(c) ? null : (v) async {".into(), body).arg("dense", "false");
        let material = Call::new("Material").inline("color: Colors.transparent").child_same_joined(tile.clone());
        assert_eq!(print(&material), "Material(color: Colors.transparent, child:\nCheckboxListTile(\n  value: v,\n  onChanged: (c) ? null : (v) async {\ngo();\nif (v) {\n  stop();\n}\n},\n  dense: false,\n)),\n");
        assert_eq!(material.flat(), format!("Material(color: Colors.transparent, child: {})", tile.flat()));
    }

    #[test]
    fn children_written_by_the_generator() {
        let text = "  children: <Widget>[\n    Switch(onChanged: (v) async {\nsafeSetState(() {});\n}),\n     odd,\n  ],\n";
        let lines = block(text, 1);
        assert_eq!(lines[0], (Some(0), "children: <Widget>[".to_string()));
        assert_eq!(lines[2], (None, "safeSetState(() {});".to_string()));
        assert_eq!(lines[4], (Some(1), " odd,".to_string()));
        let wrap = Call::new("Wrap").inline("spacing: 8.0").children(lines.clone());
        assert_eq!(print(&wrap), format!("Wrap(spacing: 8.0,\n{text}),\n"));
        let stack = Call::new("Stack").arg("alignment", "a").children(lines);
        let mut at_two = vec![];
        stack.lines(2, &mut at_two);
        let printed: String = at_two.iter().map(|(i, l)| format!("{}{l}\n", "  ".repeat(*i))).collect();
        assert_eq!(printed, "    Stack(\n      alignment: a,\n      children: <Widget>[\n        Switch(onChanged: (v) async {\nsafeSetState(() {});\n}),\n         odd,\n      ],\n    ),\n");
        assert_eq!(Call::new("Stack").children(block("  children: [\n    x,\n  ],\n", 1)).flat(), "Stack(children: [ x, ])");
    }
}
