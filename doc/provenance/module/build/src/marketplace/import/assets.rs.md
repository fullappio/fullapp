# module/build/src/marketplace/import/assets.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::catalog::{hex, percent_decode};`

```text
The pictures, animations and fonts the templates use, cached so a cloned template shows them without network.

The templates name their files by address: their own uploads as `projects/<project>/assets/<key>/<name>` (kept in
FlutterFlow's storage bucket, sometimes written with the bucket's whole address), and pictures from the web
(picsum.photos, unsplash, imgur, firebasestorage…). Each is downloaded once into the cache folder
(`<marketplace-local>/template-assets`, else `$FULLAPP_TEMPLATE_ASSETS`):

```text
<cache>/<sha256 of the reference>[:2]/<sha256><extension found from the content>
<cache>/index.json   {reference: "ab/ab12….png"}   what `ff_import::marketplace_project_at` reads
<cache>/errors.json  {reference: {error, templates}}   addresses that couldn't be fetched (dead)
```

Safe to resume: files already there aren't fetched again (`refresh` does), errors are retried (`retry_dead` for
the 404s too). Videos and sounds aren't cached: the canvas doesn't play them. A clone fetches what its template
misses (`ensure`); `fullapp --marketplace-assets <marketplace-local>` fills the cache for every template.
```

## ligne 78 — `pub fn reference(value: &str, media_field: bool) -> Option<String> {`

```text
The reference a string makes to a file, normalised (`projects/…` or `teams/…` for the bucket's own, a stray
trailing backslash dropped), or None. A web address without a media extension counts on a known picture host, or
in a field holding a picture (`media_field`: a path or image field, a component's image parameter) whatever its host
and its ending (`image.axd?picture=….jpg`, `images?q=tbn:…`): what it serves is checked when fetched (`fetch`).
```

## ligne 98 — `if media_field {`

```text
FlutterFlow's former random pictures, its search alone (« 500x500?paris cafe#4 »): Unsplash Source's address,
as the import reads it (`ff_import::Reader::asset`).
```
