# module/build/src/gate/marketplace_pages_bench.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 123 — `let address = ["http://", "https://", "projects/", "teams/", "data:", "/"].iter().any(|p| path.starts_with(p))…`

```text
Not an address at all (« 500x500?pattern »: broken in the template itself) counts with the dead ones.
```
