use super::arguments::Arguments;
use crate::{
    editor::{
        encoding,
        outline::{self, Symbol},
        printing::PrintJob,
        search::Cancellation,
    },
    foundation::{Settings, platform, udl::Library},
    state::printing,
};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::{collections::HashMap, fs, path::Path};

#[derive(Serialize)]
struct Node {
    leaves: Vec<String>,
    name: String,
}

#[derive(Serialize)]
struct List {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    leaves: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    nodes: Vec<Node>,
    root: String,
}

impl List {
    fn new(name: String, symbols: Vec<Symbol>) -> Self {
        let mut list = Self { root: name, leaves: vec![], nodes: vec![] };
        let mut groups = HashMap::new();
        for symbol in symbols {
            if symbol.children.is_empty() {
                list.leaves.push(symbol.name);
                continue;
            }
            let index = *groups.entry(symbol.name.clone()).or_insert_with(|| {
                list.nodes.push(Node { name: symbol.name, leaves: vec![] });
                list.nodes.len() - 1
            });
            list.nodes[index].leaves.extend(symbol.children.into_iter().map(|s| s.name));
        }
        list
    }

    fn write(&self, path: &Path) -> Result<()> {
        let mut name = path.as_os_str().to_owned();
        name.push(".result.json");
        let output = Path::new(&name);
        ensure!(!output.is_symlink(), "Cannot export through a symbolic link");
        platform::write(output, &serde_json::to_vec(self)?)
    }
}

impl Arguments {
    pub fn batch(&self, settings: &Settings) -> Result<bool> {
        if !self.export && !self.print {
            return Ok(false);
        }
        let path = self.paths.last().context("A file is required for export or printing")?.canonicalize()?;
        let name = path.file_name().context("Missing file name")?.to_string_lossy().into_owned();
        let (text, _) = encoding::read(&fs::read(&path)?, settings.enabled("CHECK_DETECTENCODING"))?;
        if self.export {
            let lang = self.docs.language.clone().unwrap_or_else(|| {
                let library = Library::load(&settings.resource_dir(&platform::config()));
                settings.detect_language(&library, &path, false)
            });
            let dir = settings.resource_dir(&platform::config()).join("functionList");
            let symbols = outline::parse_in(Some(&dir), &text, &lang, &Cancellation::default())?;
            List::new(name.clone(), symbols).write(&path)?;
        }
        if self.print {
            let job = PrintJob::new(settings, &name, Some(&path), &text, 0..0);
            printing::submit(&job, true)?;
        }
        Ok(true)
    }
}
