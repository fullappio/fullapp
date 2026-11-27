# module/build/src/marketplace/import/update.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 1 — `use super::catalog::{hex, media_path, valid_id};`

```text
FullApp's copy of the FlutterFlow marketplace (`marketplace-local`), brought up to date by FullApp itself, without
an account: `fullapp --marketplace-update [<marketplace-local>]`, and « Update marketplace » on the Templates page.

1. The catalogue: the published listings (`marketplace_items` where `status == PUBLISHED`) read from the
   marketplace's public Firestore at one read time: their count (`runAggregationQuery`), then 100 at a time in the
   order of their names (`runQuery`), the total checked; each listing as the former `catalog.mjs` wrote it.
2. The free templates' sources: a listing without a price (none, or 0) whose project FlutterFlow stores
   (`content_storage_path`, in the bucket of its cover) has its serialized project fetched as
   `templates/<id>.pbtxt`, when new, or when its listing's version or last update changed since it was fetched
   (`sources-state.json`; `refresh` fetches them all again).
3. The listings' pictures (cover, gallery, screenshots): those missing fetched as `catalog::media_path` names them
   (`media/<sha256 of the address>[:2]/<sha256><ext>`).
4. The checks of the former `build.py`: every listing once and as many as counted, every free source there and
   read by `proto::decode` (with no field the learned schema doesn't know: one would be lost on import), every
   picture there; `checksums.json` (size, SHA-256 and message of each source) and `decode-report.json`.

`catalog.json` and `free-sources.json` are written last (through a temporary file, then renamed): the Templates
page sees the new listings once their sources and pictures are there. Downloads go through temporary files too;
the update can be stopped and run again, it goes on where it was. It is polite to the service: a few requests at
once (`workers`), at most `rate` a second, waiting as asked when it answers 429 or 503, and the files it has are
not fetched again. What changed (listings, prices, reviews, sources, pictures) is in `update-report.json`.
```

## ligne 548 — `fn picture_urls(item: &J) -> Vec<String> {`

```text
The addresses of a listing's pictures in their order, each once: cover, gallery, screenshots.
```
