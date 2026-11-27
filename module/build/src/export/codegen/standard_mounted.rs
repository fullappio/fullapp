use super::dart_tokens::{tokens, Kind, Tokens};
use super::CodeFile;

fn mounted_of(t: &Tokens, open: usize) -> &'static str {
    let mut k = open + 1;
    while k > 0 {
        k -= 1;
        if !matches!(t.toks[k].kind, Kind::Punct(b'{')) || t.pair[k].is_none_or(|close| close < open) { continue; }
        let mut before = k;
        if before > 0 && t.ident(before - 1) == Some("async") { before -= 1; }
        if before > 0 && t.is(before - 1, b')') {
            if let Some(params) = t.pair[before - 1] {
                if (params..before).any(|i| t.ident(i) == Some("context")) { return "context.mounted"; }
            }
            continue;
        }
        if let Some(class) = (k.saturating_sub(12)..k).find(|&i| t.ident(i) == Some("class")) {
            if (class..k).any(|i| t.ident(i) == Some("State")) { return "mounted"; }
        }
    }
    "context.mounted"
}

pub(super) fn finish(files: &mut [CodeFile]) {
    for file in files.iter_mut().filter(|f| f.path.ends_with(".dart") && !f.path.starts_with("lib/custom_code/")) {
        if file.text.contains("await") && file.text.contains("context") {
            file.text = guarded(&file.text);
        }
    }
}

pub(crate) fn guarded(src: &str) -> String {
    let t = tokens(src);
    let mut inserts: Vec<(usize, String)> = vec![];
    let mut k = 0;
    while k < t.toks.len() {
        if t.ident(k) == Some("async") && t.is(k + 1, b'{') {
            if let (Some(close), Some(ret)) = (t.pair[k + 1], function_return(&t, k)) {
                Walk { t: &t, ret, mounted: mounted_of(&t, k + 1), in_finally: false, inserts: &mut inserts }.block(k + 1, close, false);
                k = close;
            }
        }
        k += 1;
    }
    inserts.sort_by_key(|(at, _)| *at);
    inserts.dedup_by_key(|(at, _)| *at);
    let mut out = String::with_capacity(src.len() + inserts.len() * 40);
    let mut last = 0;
    for (at, text) in inserts {
        out.push_str(&src[last..at]);
        out.push_str(&text);
        last = at;
    }
    out.push_str(&src[last..]);
    out
}

fn function_return(t: &Tokens, k: usize) -> Option<&'static str> {
    if k == 0 || !t.is(k - 1, b')') { return Some("return;"); }
    let open = t.pair[k - 1]?;
    if open == 0 || t.ident(open - 1).is_none() || matches!(t.ident(open - 1), Some("if" | "for" | "while" | "switch" | "catch")) { return Some("return;"); }
    let mut start = open - 1;
    while start > 0 && !matches!(t.toks[start - 1].kind, Kind::Punct(b';' | b'{' | b'}')) { start -= 1; }
    let words: Vec<&str> = (start..open - 1).map(|i| t.text(i)).filter(|w| !matches!(*w, "static" | "external" | "@" | "override")).collect();
    let ty = words.concat();
    match ty.as_str() {
        "" | "void" | "dynamic" | "Future" | "Future<void>" | "Future<dynamic>" => Some("return;"),
        _ if ty.starts_with("Future<") && ty.ends_with("?>") => Some("return null;"),
        _ => None,
    }
}

struct Walk<'a, 'b> {
    t: &'a Tokens<'b>,
    ret: &'static str,
    mounted: &'static str,
    in_finally: bool,
    inserts: &'a mut Vec<(usize, String)>,
}

impl Walk<'_, '_> {
    fn block(&mut self, open: usize, close: usize, mut awaited: bool) -> bool {
        let t = self.t;
        let mut i = open + 1;
        while i < close {
            if matches!(t.ident(i), Some("case" | "default")) {
                let mut j = i;
                while j < close && !t.is(j, b':') { j = self.skip(j) + 1; }
                i = j + 1;
                continue;
            }
            if t.is(i, b'{') {
                let end = t.pair[i].unwrap_or(close);
                awaited = self.block(i, end, awaited);
                i = end + 1;
                continue;
            }
            if let Some(word @ ("if" | "for" | "while" | "do" | "switch" | "try")) = t.ident(i) {
                let (end, after) = self.compound(i, close, word, awaited);
                awaited = after;
                i = end;
                continue;
            }
            let mut end = i;
            while end < close && !t.is(end, b';') { end = self.skip(end) + 1; }
            awaited = self.statement(i, end.min(close), awaited);
            i = end + 1;
        }
        awaited
    }

    fn skip(&self, k: usize) -> usize {
        match self.t.toks[k].kind {
            Kind::Punct(b'(' | b'[' | b'{') => self.t.pair[k].unwrap_or(k),
            _ => k,
        }
    }

    fn statement(&mut self, from: usize, to: usize, awaited: bool) -> bool {
        let (reads, awaits, guard) = self.scan(from, to, awaited);
        if guard {
            return false;
        }
        if awaited && reads {
            self.guard_before(from);
            return awaits || self.in_finally;
        }
        awaited || awaits
    }

    fn scan(&mut self, from: usize, to: usize, awaited: bool) -> (bool, bool, bool) {
        let t = self.t;
        let (mut reads, mut awaits, mut guard) = (false, false, false);
        let mut k = from;
        while k < to {
            match t.toks[k].kind {
                Kind::Ident => match t.text(k) {
                    "await" => awaits = true,
                    "mounted" => guard = true,
                    "context" if !(k > 0 && t.is(k - 1, b'.')) && !t.is(k + 1, b':') => reads = true,
                    _ => {}
                },
                Kind::Punct(b'(') => {
                    let close = t.pair[k].unwrap_or(to);
                    let after = close + 1;
                    if t.arrow(after) {
                        let end = t.expression_end(after + 2);
                        k = end;
                        continue;
                    }
                    if t.is(after, b'{') || (t.ident(after) == Some("async") && t.is(after + 1, b'{')) {
                        let open = if t.is(after, b'{') { after } else { after + 1 };
                        let body_end = t.pair[open].unwrap_or(to);
                        if open != after {
                            Walk { t, ret: "return;", mounted: self.mounted, in_finally: false, inserts: &mut *self.inserts }.block(open, body_end, awaited || awaits);
                        }
                        k = body_end + 1;
                        continue;
                    }
                }
                _ => {}
            }
            k += 1;
        }
        (reads, awaits, guard)
    }

    fn compound(&mut self, i: usize, close: usize, word: &str, awaited: bool) -> (usize, bool) {
        let t = self.t;
        let mut headers = vec![];
        let mut blocks = vec![];
        let mut j = i;
        let mut header_start = i;
        while j < close {
            if t.is(j, b'{') {
                headers.push((header_start, j));
                let end = t.pair[j].unwrap_or(close);
                blocks.push((j, end));
                j = end + 1;
                match t.ident(j) {
                    Some("else" | "catch" | "on" | "finally") => { header_start = j; j += 1; continue; }
                    Some("while") if word == "do" => { header_start = j; j += 1; continue; }
                    _ => { header_start = j; break; }
                }
            }
            if t.is(j, b';') { j += 1; break; }
            j = self.skip(j) + 1;
        }
        if header_start < j { headers.push((header_start, j.min(close))); }
        let (mut reads, mut awaits, mut guard) = (false, false, false);
        for &(from, to) in &headers {
            let (r, a, g) = self.scan(from, to, awaited);
            reads |= r;
            awaits |= a;
            guard |= g;
        }
        if guard { return (j, false); }
        let mut start = awaited;
        if awaited && reads {
            self.guard_before(i);
            start = self.in_finally;
        }
        start |= awaits;
        let looped = matches!(word, "for" | "while" | "do");
        let mut after = start;
        let mut chained = start;
        for (open, end) in blocks {
            let begin = if looped { start || self.awaits_in(open, end) } else if word == "try" { chained } else { start };
            let finally = word == "try" && open > 0 && t.ident(open - 1) == Some("finally");
            let outer = self.in_finally;
            self.in_finally = outer || finally;
            let done = self.block(open, end, begin);
            self.in_finally = outer;
            chained |= done;
            after |= done;
        }
        (j, after)
    }

    fn awaits_in(&self, open: usize, close: usize) -> bool {
        (open..close).any(|k| self.t.ident(k) == Some("await"))
    }

    fn guard_before(&mut self, k: usize) {
        let src = self.t.src;
        let mut at = self.t.toks[k].start;
        let line_start = src[..at].rfind('\n').map_or(0, |p| p + 1);
        let indent = &src[line_start..at];
        if self.in_finally {
            self.inserts.push((at, format!("if ({}) ", self.mounted)));
            return;
        }
        let text = if indent.chars().all(char::is_whitespace) {
            let mut start = line_start;
            while start > 0 {
                let previous = src[..start - 1].rfind('\n').map_or(0, |p| p + 1);
                if !src[previous..start - 1].trim_start().starts_with("//") { break; }
                start = previous;
            }
            at = start + indent.len();
            if start < line_start && !src[start..at].chars().all(char::is_whitespace) { at = line_start + indent.len(); }
            format!("if (!{}) {}\n{indent}", self.mounted, self.ret)
        } else {
            format!("if (!{}) {} ", self.mounted, self.ret)
        };
        self.inserts.push((at, text));
    }
}

#[cfg(test)]
mod tests {
    use super::guarded;

    #[test]
    fn a_context_read_after_an_await_is_guarded_once() {
        let src = "onPressed: () async {\n  showSnackbar(context, 'a');\n  await save();\n  context.pushNamed('B');\n  ScaffoldMessenger.of(context).hideCurrentSnackBar();\n  await again();\n  if (ok) { showSnackbar(context, 'b'); return; }\n},\n";
        assert_eq!(guarded(src), "onPressed: () async {\n  showSnackbar(context, 'a');\n  await save();\n  if (!context.mounted) return;\n  context.pushNamed('B');\n  ScaffoldMessenger.of(context).hideCurrentSnackBar();\n  await again();\n  if (ok) { if (!context.mounted) return; showSnackbar(context, 'b'); return; }\n},\n");
        assert_eq!(guarded(&guarded(src)), guarded(src));
    }

    #[test]
    fn branches_closures_and_return_values() {
        let src = "Future<User?> signIn(BuildContext context) async {\n  try {\n    final u = await auth();\n    return u;\n  } on Exception catch (e) {\n    _error(context, e);\n    return null;\n  }\n}\n";
        assert_eq!(guarded(src), "Future<User?> signIn(BuildContext context) async {\n  try {\n    final u = await auth();\n    return u;\n  } on Exception catch (e) {\n    if (!context.mounted) return null;\n    _error(context, e);\n    return null;\n  }\n}\n");
        let src = "() async {\n  await a();\n  await stream(onData: (x) async { await block(context, x); }, builder: (context) => Text('x'));\n}";
        assert_eq!(guarded(src), "() async {\n  await a();\n  await stream(onData: (x) async { if (!context.mounted) return; await block(context, x); }, builder: (context) => Text('x'));\n}");
        let src = "Future<int> f(BuildContext context) async {\n  await a();\n  return Theme.of(context).hashCode;\n}";
        assert_eq!(guarded(src), src);
        let src = "() async {\n  await a();\n  // ignore: unused_local_variable\n  final x = await pick(context);\n  try { await b(); } finally { ScaffoldMessenger.of(context).hideCurrentSnackBar(); }\n}";
        assert_eq!(guarded(src), "() async {\n  await a();\n  if (!context.mounted) return;\n  // ignore: unused_local_variable\n  final x = await pick(context);\n  try { await b(); } finally { if (context.mounted) ScaffoldMessenger.of(context).hideCurrentSnackBar(); }\n}");
        let src = "class _PState extends State<P> {\n  @override\n  void initState() {\n    super.initState();\n    SchedulerBinding.instance.addPostFrameCallback((_) async {\n      await a(context);\n      await a(context);\n    });\n  }\n}";
        assert!(guarded(src).contains("      await a(context);\n      if (!mounted) return;\n      await a(context);\n"), "{}", guarded(src));
        let src = "() async {\n  await a();\n  if (!context.mounted) return;\n  context.pop();\n}";
        assert_eq!(guarded(src), src);
        let src = "() async {\n  for (final x in xs) {\n    showSnackbar(context, x);\n    await wait();\n  }\n}";
        assert_eq!(guarded(src), "() async {\n  for (final x in xs) {\n    if (!context.mounted) return;\n    showSnackbar(context, x);\n    await wait();\n  }\n}");
    }
}
