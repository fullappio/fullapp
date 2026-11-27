# module/build/src/ai/builder/project.rs

Provenance des mesures tirée des commentaires de ce fichier, retirés du code le 27/11/2026.

## ligne 20 — `pub const PROJECT_FILE: &str = "fullapp/project.json";`

```text
The builder's project as the agent edits it: fullapp/project.json in the code folder. FlutterFlow's agent edits
the project through FlutterFlow's own tools ("Chat with a coding agent that edits this FlutterFlow Studio project
through the FlutterFlow MCP tools.", 0x3f75360), so what it builds shows up in the editor; here the agent edits
the same project as a file, and FullApp loads it back after each turn.
```

## ligne 281 — `pub(crate) const MEDIA_PROJECT_FILE: &str = ".project-file";`

```text
Beside the agent's project.json: the builder's own project file, which its media are found from
(`media::local_path`: `medica.media/x.jpg` is beside it). The agent's checks run in other processes
(`--check-dart`, `--check-project`, the MCP server), which otherwise look for them from the agent's folder and
call every image of such a project missing.
```
