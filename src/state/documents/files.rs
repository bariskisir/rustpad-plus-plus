use super::*;
use crate::{
    editor::encoding,
    foundation::{large_file::Opening, platform},
};
use anyhow::Context as _;
use std::{fs, path::Path};

type Loaded = (PathBuf, String, Format, Option<SystemTime>, bool);

pub(super) fn load(
    path: PathBuf,
    defaults: &Format,
    opening: Opening,
    detect: bool,
) -> anyhow::Result<Option<Loaded>> {
    let path = path.canonicalize().with_context(|| path.display().to_string())?;
    let metadata = path.metadata()?;
    if !opening.approve(&path, metadata.len()) {
        return Ok(None);
    }
    let modified = metadata.modified().ok();
    let (text, mut format) = encoding::read(&fs::read(&path)?, detect)?;
    if !text.contains('\n') {
        format.eol = defaults.eol;
    }
    if format.encoding == "AS_UTF_8" && text.is_ascii() {
        format.encoding.clone_from(&defaults.encoding);
    }
    Ok(Some((path, text, format, modified, metadata.permissions().readonly())))
}

impl Pad {
    pub(super) fn opened_path(&mut self, path: &Path) {
        self.settings.remove_recent(path);
        if let Some(parent) = path.parent() {
            self.settings.values.insert("last_directory".into(), platform::display(parent));
        }
    }
    pub fn open_paths(&mut self, paths: Vec<PathBuf>, w: &mut Window, cx: &mut Context<Self>) {
        self.open_arguments(paths, Default::default(), w, cx)
    }
    pub fn open_arguments(
        &mut self,
        paths: Vec<PathBuf>,
        options: crate::app::arguments::OpenOptions,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let requested = paths.len();
        let paths = self.dispatch_file_types(paths, options.session.is_some(), w, cx);
        let complete = paths.len() == requested;
        if paths.is_empty() && options.session.is_none() {
            return;
        }
        let defaults = self.settings.open_format();
        let detect = self.settings.enabled("CHECK_DETECTENCODING");
        let opening = self.settings.large_file_opening();
        let expand = !options.workspace && self.settings.enabled("OPENSAVEDIR_CHECK_DROPFOLDEROPENFILES");
        self.work(
            w,
            cx,
            move || {
                let mut files = Vec::new();
                let mut dirs = Vec::new();
                for path in paths {
                    if options.workspace && !path.is_dir() {
                        continue;
                    }
                    if expand && path.is_dir() {
                        for entry in fs::read_dir(path)? {
                            let entry = entry?;
                            if entry.file_type()?.is_file() {
                                files.push(load(entry.path(), &defaults, opening, detect))
                            }
                        }
                    } else if path.is_dir() {
                        dirs.push(path)
                    } else {
                        files.push(load(path, &defaults, opening, detect))
                    }
                }
                Ok((files, dirs))
            },
            move |pad, (files, dirs), w, cx| {
                for dir in dirs {
                    pad.folder(dir, w, cx)
                }
                let mut errors = vec![];
                let mut created = std::collections::HashSet::new();
                let mut complete = complete;
                for item in files {
                    match item {
                        Ok(None) => complete = false,
                        Ok(Some((path, text, format, modified, readonly))) => {
                            pad.opened_path(&path);
                            if let Some(i) = pad.docs.iter().position(|doc| doc.path.as_ref() == Some(&path)) {
                                pad.select(i, w, cx)
                            } else {
                                if pad.docs.len() == 1
                                    && pad.workspace.second.is_none()
                                    && pad.doc().path.is_none()
                                    && !pad.doc().changed()
                                    && pad.doc().saved.is_empty()
                                    && !pad.doc().pinned
                                    && !pad.doc().renamed
                                {
                                    pad.docs.clear();
                                    pad.workspace.recent_tabs.clear();
                                    pad.untitled = 0;
                                }
                                pad.add(Some(path), text, format, modified, w, cx);
                                created.insert(pad.doc().id);
                            }
                            pad.current().file_readonly = readonly;
                            pad.current().readonly |= options.readonly;
                            if options.monitor && !pad.doc().changed() {
                                pad.current().monitoring = true
                            }
                            if let Some(language) = &options.language {
                                pad.language(language, cx)
                            }
                            if let Some(pos) = options.offset(&pad.input().read(cx).value()) {
                                pad.highlight(pos..pos, cx)
                            }
                        }
                        Err(e) => errors.push(format!("{e:#}")),
                    }
                }
                if let Some(active) = options.active
                    && let Some(index) = pad.docs.iter().position(|doc| doc.path.as_ref() == Some(&active))
                {
                    pad.select(index, w, cx);
                }
                if let Some(layout) = options.session.as_ref().and_then(|file| file.layout.as_ref()) {
                    pad.apply_session_layout(layout, &created, w, cx);
                }
                if errors.is_empty()
                    && complete
                    && !pad.exiting
                    && !pad.waiting
                    && pad.settings.enabled("SESSIONININST_RADIO")
                    && let Some(file) = options.session.filter(|session| session.writable)
                {
                    pad.recovery.linked = Some(file);
                }
                if !errors.is_empty() {
                    pad.alert(errors.join("\n"), cx)
                }
            },
        )
    }
}
