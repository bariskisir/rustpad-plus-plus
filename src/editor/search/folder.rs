use super::*;
use crate::{
    editor::encoding,
    foundation::{Settings, platform, session},
};
use anyhow::{Result, ensure};
use std::{collections::HashMap, fs, time::SystemTime};

pub struct OpenFile {
    pub id: usize,
    pub value: gpui_kit::SharedString,
    pub modified: Option<SystemTime>,
    pub protected: bool,
}

pub type OpenFiles = HashMap<PathBuf, OpenFile>;

#[derive(Default)]
pub struct Summary {
    pub count: usize,
    pub files: usize,
    pub skipped: usize,
    pub updates: Vec<(usize, String, SystemTime)>,
}

type Projects = Option<Vec<Arc<crate::foundation::projects::Node>>>;

impl Query {
    fn search_paths(&self, stop: &Cancellation, projects: Projects) -> Result<Vec<PathBuf>> {
        let Some(roots) = projects else {
            return self.candidates(stop);
        };
        ensure!(!roots.is_empty(), "Select a project panel.");
        let filters = filters::Filters::new(&self.filter)?;
        let mut files = vec![];
        for root in roots {
            root.files(&mut files);
        }
        let mut seen = std::collections::HashSet::new();
        let mut paths = Vec::new();
        for file in files {
            if stop.cancelled() {
                break;
            }
            if !file.file_name().is_some_and(|s| filters.accepts_file(&s.to_string_lossy())) {
                continue;
            }
            if let Ok(metadata) = fs::symlink_metadata(&file)
                && metadata.is_file()
                && metadata.len() <= 32 * 1024 * 1024
                && let Ok(path) = file.canonicalize()
                && seen.insert(path.clone())
            {
                paths.push(path);
            }
        }
        Ok(paths)
    }

    #[cfg(test)]
    pub fn files(&self) -> Result<Vec<Hit>> {
        self.files_with(&OpenFiles::new(), &Cancellation::default(), None, true).map(|(hits, _)| hits)
    }

    pub fn files_with(
        &self,
        open: &OpenFiles,
        stop: &Cancellation,
        projects: Projects,
        detect: bool,
    ) -> Result<(Vec<Hit>, usize)> {
        let re = self.compile()?;
        let mut hits = vec![];
        let mut searched = 0;
        for path in self.search_paths(stop, projects)? {
            if stop.cancelled() {
                break;
            }
            if let Some(file) = open.get(&path) {
                searched += 1;
                collect(&file.value, &re, &path, Some(file.id), 0..file.value.len(), &mut hits)?;
                continue;
            }
            let Ok(data) = fs::read(&path) else { continue };
            let Ok((text, _)) = encoding::read(&data, detect) else { continue };
            if !text.contains('\0') {
                searched += 1;
                collect(&text, &re, &path, None, 0..text.len(), &mut hits)?;
            }
        }
        Ok((hits, searched))
    }

    pub fn replace_files(
        &self,
        open: &OpenFiles,
        settings: &Settings,
        stop: &Cancellation,
        projects: Projects,
    ) -> Result<Summary> {
        let re = self.compile()?;
        let mut report = Summary::default();
        for path in self.search_paths(stop, projects)? {
            if stop.cancelled() {
                break;
            }
            if self.replace_file(&path, &re, open.get(&path), settings, &mut report).is_err() {
                report.skipped += 1;
            }
        }
        Ok(report)
    }

    fn replace_file(
        &self,
        path: &Path,
        re: &Pattern,
        open: Option<&OpenFile>,
        settings: &Settings,
        report: &mut Summary,
    ) -> Result<()> {
        let metadata = fs::symlink_metadata(path)?;
        ensure!(metadata.is_file() && !metadata.permissions().readonly(), "Read-only file");
        let stamp = metadata.modified()?;
        let bytes = fs::read(path)?;
        let (text, format) = encoding::read(&bytes, settings.enabled("CHECK_DETECTENCODING"))?;
        ensure!(!text.contains('\0'), "Binary file");
        let (count, next) = self.replace_matches(re, &text)?;
        if count == 0 {
            return Ok(());
        }
        if let Some(file) = open {
            ensure!(
                !file.protected && file.modified == Some(stamp) && file.value.as_str() == text,
                "Unsaved changes"
            );
        }
        ensure!(format.encode(&text)? == bytes, "Cannot preserve file format");
        if next == text {
            return Ok(());
        }
        let output = format.encode(&next)?;
        ensure!(
            !path.is_symlink() && path.metadata()?.modified()? == stamp && fs::read(path)? == bytes,
            "File changed on disk"
        );
        session::backup_on_save(path, settings)?;
        platform::write(path, &output)?;
        if let Some(file) = open {
            report.updates.push((file.id, next, path.metadata()?.modified()?));
        }
        report.files += 1;
        report.count += count;
        Ok(())
    }
}
