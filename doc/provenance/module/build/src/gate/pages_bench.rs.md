# module/build/src/gate/pages_bench.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `pub(crate) mod tests {`

```text
The page bench (golden/page/): every page of the real projects (golden/project/*.json and the built-in
sample, kitchen sink and custom sample) drawn by the canvas and by the exported Flutter app, on an iPhone and an
Android phone, box by box and pixel by pixel. T6 (src/canvas_t6.rs) checks widgets one by one; this bench checks
them together, as projects use them.

`cargo test pages_export -- --ignored` writes each project's app into `$PAGES_OUT/<project>/` (target/pages by
default): the generated code (`codegen::all_files`) of the project with every node's id as its Testing Key, its
pictures, `lib/pages_bench.dart` (the pages, the devices) and the test `golden/page/test/pages_test.dart`;
`flutter test` there draws each page into golden/page/ref/<project>/<device>/<page>.png and writes each node's
box with the app's errors into <page>.json; `cargo test pages_bench -- --ignored --nocapture` draws the same pages
with the canvas and scores them. golden/page/run.sh does all of it, golden/page/README.md tells how to read it.
```
