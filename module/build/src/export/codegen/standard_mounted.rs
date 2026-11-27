//! The guard Flutter's documentation writes before a `BuildContext` is read again after an `await`
//! (`use_build_context_synchronously`, PLAN_CODE_PROPRE.md phase 6): `if (!context.mounted) return;`. A step of
//! `standard::finish`, over the code the generator writes (not the person's custom code).
//!
//! An action that awaits (an API call, a dialog, a picker…) and then reads `context` (a navigation, a snack bar, the
//! next action) used it even when its page had been closed meanwhile: Flutter threw (`Looking up a deactivated widget's
//! ancestor is unsafe`) or acted on a page that was gone. With the guard the action stops there.
//!
//! The step reads the Dart as tokens (crate::export::codegen::dart_tokens), function body by function body (`async {`): it
//! follows the statements in order, knows when an `await` has run since the start or since the last guard, and puts
//! the guard before the first statement that then reads `context` (in an `if`'s condition, a loop's header, a block
//! of its own). An `if` / `else`'s branches each start from what ran before the `if`; a `try`'s `catch` and `finally`
//! from its `try` too; a loop whose body awaits awaits before its body runs again. A closure (`(x) async { … }`) passed
//! after an `await`, or that awaits itself, gets its guard inside. The guard returns what the function returns:
//! nothing (`void`, `Future<void>`, a closure), `null` (`Future<T?>`); a function returning another value is left as
//! it is.

use super::dart_tokens::{tokens, Kind, Tokens};
use super::CodeFile;

/// What the guard checks: the `BuildContext` passed to the function (`context.mounted`), or, in a State's method
/// without one (`initState`), the State's own (`mounted`, what the lint asks there).
fn mounted_of(t: &Tokens, open: usize) -> &'static str {
    // The brackets around the body, innermost first: the first function whose parameters name `context` passes it;
    // a class body reached first means the State's `context`.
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
        // A State's body (`class _PState extends State<P> {`).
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

/// `src` with the guard before each statement that reads `context` after an `await` (see the top of this file).
pub(crate) fn guarded(src: &str) -> String {
    let t = tokens(src);
    let mut inserts: Vec<(usize, String)> = vec![];
    let mut k = 0;
    while k < t.toks.len() {
        if t.ident(k) == Some("async") && t.is(k + 1, b'{') {
            if let (Some(close), Some(ret)) = (t.pair[k + 1], function_return(&t, k)) {
                Walk { t: &t, ret, mounted: mounted_of(&t, k + 1), in_finally: false, inserts: &mut inserts }.block(k + 1, close, false);
                // The bodies inside it were walked with it.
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

/// What the guard returns in the function whose body starts after the `async` at `k`: `return;` for a closure or a
/// function returning nothing, `return null;` for `Future<T?>`, None for a function that returns another value.
fn function_return(t: &Tokens, k: usize) -> Option<&'static str> {
    if k == 0 || !t.is(k - 1, b')') { return Some("return;"); }
    let open = t.pair[k - 1]?;
    // A function's name before its parameters; anything else is a closure.
    if open == 0 || t.ident(open - 1).is_none() || matches!(t.ident(open - 1), Some("if" | "for" | "while" | "switch" | "catch")) { return Some("return;"); }
    // Its return type: the tokens before the name, back to the previous declaration or statement.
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
    /// What the guard returns in this function.
    ret: &'static str,
    /// What it checks (`mounted_of`).
    mounted: &'static str,
    /// In a `finally` block, which can't return: the statement runs only while the context is mounted.
    in_finally: bool,
    inserts: &'a mut Vec<(usize, String)>,
}

impl Walk<'_, '_> {
    /// The statements between the braces `open` and `close`, `awaited` when an `await` may have run before them; whether
    /// one may have run at their end.
    fn block(&mut self, open: usize, close: usize, mut awaited: bool) -> bool {
        let t = self.t;
        let mut i = open + 1;
        while i < close {
            // A `case …:` / `default:` label: the statements follow it.
            if matches!(t.ident(i), Some("case" | "default")) {
                let mut j = i;
                while j < close && !t.is(j, b':') { j = self.skip(j) + 1; }
                i = j + 1;
                continue;
            }
            // A block of its own.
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
            // A simple statement, to its `;`.
            let mut end = i;
            while end < close && !t.is(end, b';') { end = self.skip(end) + 1; }
            awaited = self.statement(i, end.min(close), awaited);
            i = end + 1;
        }
        awaited
    }

    /// The index of the token that ends the one at `k`: its closing bracket for an opening one, else `k`.
    fn skip(&self, k: usize) -> usize {
        match self.t.toks[k].kind {
            Kind::Punct(b'(' | b'[' | b'{') => self.t.pair[k].unwrap_or(k),
            _ => k,
        }
    }

    /// A statement's tokens `from..to` read in order: whether it reads `context` (outside the closures it passes) and
    /// awaits, its closures walked; the guard put before it when an `await` ran before and it reads `context`. Returns
    /// whether an `await` may have run at its end.
    fn statement(&mut self, from: usize, to: usize, awaited: bool) -> bool {
        let (reads, awaits, guard) = self.scan(from, to, awaited);
        if guard {
            // Already guarded (`if (!context.mounted) return;`): nothing has run since.
            return false;
        }
        if awaited && reads {
            self.guard_before(from);
            return awaits || self.in_finally;
        }
        awaited || awaits
    }

    /// Reads the tokens `from..to` of one statement (or a header): whether they read `context`, await, are a guard; the
    /// closures in them walked as functions of their own (an async one starting `awaited`, or after an `await` of the
    /// statement before it).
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
                    // A closure: its parameters and its body are its own (`(context) => …`, `(x) { … }`).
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
                            // An async closure: guarded inside, after what ran before it.
                            Walk { t, ret: "return;", mounted: self.mounted, in_finally: false, inserts: &mut *self.inserts }.block(open, body_end, awaited || awaits);
                        }
                        k = body_end + 1;
                        continue;
                    }
                    // Arguments: read on (a closure among them is found there).
                }
                _ => {}
            }
            k += 1;
        }
        (reads, awaits, guard)
    }

    /// An `if`, a loop, a `switch` or a `try` starting at `i`: its headers read like a statement, its blocks walked.
    /// Returns its end (the token after it) and whether an `await` may have run then.
    fn compound(&mut self, i: usize, close: usize, word: &str, awaited: bool) -> (usize, bool) {
        let t = self.t;
        // The headers (conditions, `catch (e)`) and the blocks, in order; a branch without braces ends at its `;`.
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
                    // do { … } while (…);
                    Some("while") if word == "do" => { header_start = j; j += 1; continue; }
                    _ => { header_start = j; break; }
                }
            }
            if t.is(j, b';') { j += 1; break; }
            j = self.skip(j) + 1;
        }
        // Without braces (`if (x) foo(context);`), or the do-while's condition: read with the headers.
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
            // A loop's body that awaits runs again after it.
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

    /// Whether the tokens between `open` and `close` hold an `await`.
    fn awaits_in(&self, open: usize, close: usize) -> bool {
        (open..close).any(|k| self.t.ident(k) == Some("await"))
    }

    /// The guard before the statement whose first token is `k`: on a line of its own, above the comments that go with
    /// the statement (`// ignore: …`), when the statement starts its line. In a `finally` block, which can't return,
    /// the statement itself is guarded (`if (context.mounted) …;`).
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
            // Above the comment lines just before the statement.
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
        // Again: nothing more.
        assert_eq!(guarded(&guarded(src)), guarded(src));
    }

    #[test]
    fn branches_closures_and_return_values() {
        // A branch that awaits: what follows the `if` is guarded; inside a block on one line, the guard too.
        let src = "Future<User?> signIn(BuildContext context) async {\n  try {\n    final u = await auth();\n    return u;\n  } on Exception catch (e) {\n    _error(context, e);\n    return null;\n  }\n}\n";
        assert_eq!(guarded(src), "Future<User?> signIn(BuildContext context) async {\n  try {\n    final u = await auth();\n    return u;\n  } on Exception catch (e) {\n    if (!context.mounted) return null;\n    _error(context, e);\n    return null;\n  }\n}\n");
        // A closure passed after an await is guarded inside; a closure's own `context` parameter isn't the page's.
        let src = "() async {\n  await a();\n  await stream(onData: (x) async { await block(context, x); }, builder: (context) => Text('x'));\n}";
        assert_eq!(guarded(src), "() async {\n  await a();\n  await stream(onData: (x) async { if (!context.mounted) return; await block(context, x); }, builder: (context) => Text('x'));\n}");
        // A function returning a value isn't changed.
        let src = "Future<int> f(BuildContext context) async {\n  await a();\n  return Theme.of(context).hashCode;\n}";
        assert_eq!(guarded(src), src);
        // A comment that goes with the statement stays on it; a `finally` can't return; a State's method without a
        // `context` checks the State's `mounted`.
        let src = "() async {\n  await a();\n  // ignore: unused_local_variable\n  final x = await pick(context);\n  try { await b(); } finally { ScaffoldMessenger.of(context).hideCurrentSnackBar(); }\n}";
        assert_eq!(guarded(src), "() async {\n  await a();\n  if (!context.mounted) return;\n  // ignore: unused_local_variable\n  final x = await pick(context);\n  try { await b(); } finally { if (context.mounted) ScaffoldMessenger.of(context).hideCurrentSnackBar(); }\n}");
        let src = "class _PState extends State<P> {\n  @override\n  void initState() {\n    super.initState();\n    SchedulerBinding.instance.addPostFrameCallback((_) async {\n      await a(context);\n      await a(context);\n    });\n  }\n}";
        assert!(guarded(src).contains("      await a(context);\n      if (!mounted) return;\n      await a(context);\n"), "{}", guarded(src));
        // An already guarded statement.
        let src = "() async {\n  await a();\n  if (!context.mounted) return;\n  context.pop();\n}";
        assert_eq!(guarded(src), src);
        // A loop that awaits reads context again on its next turn.
        let src = "() async {\n  for (final x in xs) {\n    showSnackbar(context, x);\n    await wait();\n  }\n}";
        assert_eq!(guarded(src), "() async {\n  for (final x in xs) {\n    if (!context.mounted) return;\n    showSnackbar(context, x);\n    await wait();\n  }\n}");
    }
}
