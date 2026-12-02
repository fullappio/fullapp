use crate::studio::{save_project, ProjectEntry};
use crate::core::model::{new_id, Project};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

fn companions(file: &Path) -> [PathBuf; 4] {
    let studios = fullapp_module::ProjectDirs::new(file);
    [file.with_extension("media"), file.with_extension("history"), studios.design, studios.screens]
}

pub(super) fn duplicate(entry: &ProjectEntry) -> io::Result<PathBuf> {
    let parent = entry
        .path
        .parent()
        .ok_or_else(|| io::Error::other("Project has no parent directory"))?;
    let (file, stage) = loop {
        let name = format!("project-{}", new_id());
        let file = parent.join(format!("{name}.json"));
        let stage = parent.join(format!(".fullapp-copy-{name}"));
        match fs::create_dir(&stage) {
            Ok(()) => {
                if !file.exists() && companions(&file).iter().all(|path| !path.exists()) {
                    break (file, stage);
                }
                fs::remove_dir(stage)?;
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };

    let result = (|| {
        let staged_project = beside(&stage, &file);
        let mut project = entry.project.clone();
        project.settings.remove(crate::core::project_setting::cloud_backup::ID.name());
        crate::core::project_setting::cloud_backup::ensure(&mut project);
        project.name = format!("{} copy", project.name);
        rebase_media(&mut project, &entry.path, &file);
        let mut moves = Vec::new();
        for (source, destination) in companions(&entry.path).into_iter().zip(companions(&file)) {
            if source.try_exists()? {
                let staged = beside(&stage, &destination);
                copy_dir(&source, &staged)?;
                if staged
                    .extension()
                    .is_some_and(|extension| extension == "history")
                {
                    rebase_history(&staged, &entry.path, &file)?;
                }
                moves.push((staged, destination));
            }
        }
        save_project(&staged_project, &project)?;
        moves.push((staged_project, file.clone()));
        move_files(&moves)
    })();
    let cleanup = fs::remove_dir_all(&stage);
    result.and(cleanup).map(|()| file)
}

pub(super) fn delete(file: &Path) -> io::Result<()> {
    let mut sources = vec![file.to_owned()];
    for path in companions(file) {
        match fs::symlink_metadata(&path) {
            Ok(_) => sources.push(path),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let stage = loop {
        let stage = file.with_file_name(format!(".fullapp-delete-{}", new_id()));
        match fs::create_dir(&stage) {
            Ok(()) => break stage,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    };
    let moves: Vec<_> = sources
        .into_iter()
        .map(|source| {
            let destination = beside(&stage, &source);
            (source, destination)
        })
        .collect();
    if let Err(error) = move_files(&moves) {
        let _ = fs::remove_dir(&stage);
        return Err(error);
    }
    fs::remove_dir_all(&stage).map_err(|error| {
        io::Error::other(format!(
            "Project moved to {}, but cleanup failed: {error}",
            stage.display()
        ))
    })
}

fn beside(directory: &Path, file: &Path) -> PathBuf {
    directory.join(
        file.file_name()
            .expect("project and companion paths have filenames"),
    )
}

fn move_files(moves: &[(PathBuf, PathBuf)]) -> io::Result<()> {
    for (i, (from, to)) in moves.iter().enumerate() {
        if let Err(error) = fs::rename(from, to) {
            let mut recovery = Vec::new();
            for (from, to) in moves[..i].iter().rev() {
                if let Err(error) = fs::rename(to, from) {
                    recovery.push(format!("{}: {error}", to.display()));
                }
            }
            return if recovery.is_empty() {
                Err(error)
            } else {
                Err(io::Error::other(format!(
                    "{error}. Could not restore {}",
                    recovery.join(", ")
                )))
            };
        }
    }
    Ok(())
}

fn copy_dir(source: &Path, destination: &Path) -> io::Result<()> {
    if !fs::symlink_metadata(source)?.is_dir() {
        return Err(io::Error::other(format!(
            "Expected a project directory at {}",
            source.display()
        )));
    }
    fs::create_dir(destination)?;
    for child in fs::read_dir(source)? {
        let child = child?;
        let target = destination.join(child.file_name());
        let kind = child.file_type()?;
        if kind.is_dir() {
            copy_dir(&child.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(child.path(), target)?;
        } else {
            return Err(io::Error::other(format!(
                "Cannot copy {}",
                child.path().display()
            )));
        }
    }
    Ok(())
}

fn rebase_history(directory: &Path, source: &Path, destination: &Path) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_file()
            || !path
                .extension()
                .is_some_and(|extension| extension == "json")
        {
            continue;
        }
        let bytes = fs::read(&path)?;
        let Ok(mut snapshot) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        let Some(value) = snapshot.get_mut("project") else {
            continue;
        };
        let Ok(mut project) = crate::core::model::project_from_value(value.clone()) else {
            continue;
        };
        rebase_media(&mut project, source, destination);
        *value = crate::core::model::project_to_value(&project);
        fs::write(path, serde_json::to_vec_pretty(&snapshot)?)?;
    }
    Ok(())
}

fn rebase_media(project: &mut Project, source: &Path, destination: &Path) {
    let original = source.with_extension("media");
    let Ok(original) = original.canonicalize() else {
        return;
    };
    let copied = destination.with_extension("media");
    let Some(copied) = copied.file_name() else {
        return;
    };
    let replace = |value: &mut String| {
        if value.is_empty() || crate::render::media::is_remote(value) {
            return;
        }
        let resolved = crate::render::media::local_path_in(value, Some(source.to_owned()));
        if let Ok(resolved) = resolved.canonicalize() {
            if let Ok(relative) = resolved.strip_prefix(&original) {
                *value = Path::new(copied)
                    .join(relative)
                    .to_string_lossy()
                    .into_owned();
            }
        }
    };
    project.assets.iter_mut().for_each(replace);
    for (key, value) in &mut project.settings {
        if key.starts_with(crate::core::project_setting::assets::PREFIX) {
            replace(value);
        }
    }
    if let Some(mut files) = crate::core::project_setting::theme::ICON_FONTS.parse::<BTreeMap<String, String>>(project) {
        files.values_mut().for_each(replace);
        if let Ok(updated) = serde_json::to_string(&files) {
            crate::core::project_setting::theme::ICON_FONTS.set(project, updated);
        }
    }
    let roots = project.pages.iter_mut().map(|page| &mut page.root).chain(
        project
            .components
            .iter_mut()
            .map(|component| &mut component.root),
    );
    for root in roots {
        root.walk_mut(&mut |node| {
            use crate::core::model::Kind;
            let props = &mut node.props;
            match node.kind {
                Kind::Image | Kind::CircleImage if !props.image_path().is_empty() => {
                    replace(props.image_path_mut())
                }
                Kind::GoogleMap => {
                    if let Some(image) = props.spec.get_mut("marker_image") {
                        replace(image);
                    }
                }
                Kind::LottieAnimation | Kind::RiveAnimation => {
                    if crate::widget::animation::asset_path(props, node.kind).is_some() {
                        if let Some(path) = props.spec.get_mut("path") {
                            replace(path);
                        } else {
                            replace(props.label_mut());
                        }
                    }
                }
                Kind::ShaderWrapper | Kind::ShaderFill if props.shader().custom => {
                    replace(&mut props.shader_mut().asset)
                }
                _ => {}
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_and_delete_keep_the_project_and_its_files_together() {
        let root = std::env::temp_dir().join(format!(
            "fullapp-project-files-{}-{}",
            std::process::id(),
            new_id()
        ));
        fs::create_dir(&root).unwrap();
        let original = root.join("original.json");
        let [media, _, design, screens] = companions(&original);
        for path in [&media, &design, &screens] {
            fs::create_dir(path).unwrap();
        }
        let image = media.join("photo.png");
        fs::write(&image, b"project photo").unwrap();
        fs::write(design.join("design.json"), b"design").unwrap();
        fs::write(screens.join("screens.json"), b"screens").unwrap();

        let mut project = crate::core::model::project_from_template("Travel App", "Original");
        project.assets.push(image.to_string_lossy().into_owned());
        save_project(&original, &project).unwrap();
        crate::editor::versions::capture(&original, &project, "Original version", false).unwrap();
        let entry = ProjectEntry {
            path: original.clone(),
            project,
        };

        let copied = duplicate(&entry).unwrap();
        let [copy_media, _, copy_design, copy_screens] = companions(&copied);
        let saved = crate::core::model::project_from_json(&fs::read_to_string(&copied).unwrap()).unwrap();
        assert_eq!(saved.name, "Original copy");
        let paths = |project: &Project| {
            crate::render::media::local_path_in(project.assets.last().unwrap(), Some(copied.clone()))
        };
        assert_eq!(paths(&saved), copy_media.join("photo.png"));
        assert_eq!(
            paths(&crate::editor::versions::list(&copied).unwrap()[0].project),
            copy_media.join("photo.png")
        );
        assert_eq!(
            fs::read(copy_design.join("design.json")).unwrap(),
            b"design"
        );
        assert_eq!(
            fs::read(copy_screens.join("screens.json")).unwrap(),
            b"screens"
        );

        delete(&original).unwrap();
        assert!(!original.exists());
        assert!(companions(&original).iter().all(|path| !path.exists()));
        assert_eq!(fs::read(paths(&saved)).unwrap(), b"project photo");
        delete(&copied).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn move_failure_restores_already_moved_files() {
        let root = std::env::temp_dir().join(format!(
            "fullapp-project-move-{}-{}",
            std::process::id(),
            new_id()
        ));
        fs::create_dir(&root).unwrap();
        let original = root.join("original");
        let moved = root.join("moved");
        fs::write(&original, b"keep me").unwrap();
        let result = move_files(&[
            (original.clone(), moved.clone()),
            (root.join("missing"), root.join("never")),
        ]);
        assert!(result.is_err());
        assert!(!moved.exists());
        assert_eq!(fs::read(&original).unwrap(), b"keep me");
        fs::remove_dir_all(root).unwrap();
    }
}
