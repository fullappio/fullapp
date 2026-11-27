# module/build/src/render/layout/reserved.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 137 — `pub fn image_error(cx: &mut BuildCx, source: &str, broken_icon: bool) -> Option<BoxId> {`

```text
What an `Image` whose picture failed to load builds in the app (`_ImageState.build`), in the preview and T6 (the
app in debug): with an `errorBuilder` (`broken_icon`: an Image's Show Error Image, `Center(child:
Icon(Icons.broken_image_outlined))`), else `_debugBuildErrorWidget`: `Stack(alignment: center)` of
`Positioned.fill(Placeholder(color: Color(0xCF8D021F)))` and `Padding(4) › FittedBox › Text('$error', textAlign:
center, style: TextStyle(shadows: [Shadow(blurRadius: 1)]))`. Not sized like the picture: the `Image`'s width and
height are the `RawImage`'s, which isn't built. `None` while the picture loads or once it has, and in the editor.
```

## ligne 156 — `pub fn error_box(cx: &mut BuildCx, message: String) -> BoxId {`

```text
Flutter's debug image error (`Image._debugBuildErrorWidget`): a red-crossed placeholder of at most 400 × 400 under
the error's text, fitted, in a Stack.
```
