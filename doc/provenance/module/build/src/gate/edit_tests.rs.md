# module/build/src/gate/edit_tests.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 85 — `const REFUSED_DELETES: [Kind; 3] = [Kind::DataTableHeader, Kind::SlidableActionWidget, Kind::PlaceholderWidget…`

```text
Widgets the original refuses to delete where kitchen_sink has them (app.rs `delete_selected`): a table's header
(FFPaginatedDataTableClass.deleteChild 0xba0ce4), a slidable tile's only action (FFListTileClass.deleteChild
0xba0ac8), an instance's child slot content (childSlotDeleteMessage 0xba1710).
```
