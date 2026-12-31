use super::{platform, xml::escaped};
use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(Default, Clone)]
pub struct Entry {
    pub path: PathBuf,
    pub anchor: usize,
    pub cursor: usize,
    pub first: usize,
    pub x: usize,
    pub language: String,
    pub readonly: bool,
    pub color: usize,
    pub pinned: bool,
    pub wrap: Option<bool>,
    pub marks: Vec<usize>,
    pub folds: Vec<usize>,
}

#[derive(Default, Clone)]
pub struct Layout {
    pub views: [Vec<Entry>; 2],
    pub selected: [usize; 2],
    pub right: bool,
}

fn number(node: roxmltree::Node<'_, '_>, name: &str) -> usize {
    node.attribute(name).and_then(|s| s.parse().ok()).unwrap_or_default()
}

impl Entry {
    fn parse(node: roxmltree::Node<'_, '_>) -> Result<Self> {
        let flag = |key| matches!(node.attribute(key), Some("yes" | "true" | "1"));
        let lines = |key: &str| {
            node.children()
                .filter(|n| n.has_tag_name(key))
                .filter_map(|n| n.attribute("line")?.parse().ok())
                .collect()
        };
        Ok(Self {
            path: node.attribute("filename").context("Missing file name")?.into(),
            anchor: number(node, "startPos"),
            cursor: number(node, "endPos"),
            first: number(node, "firstVisibleLine"),
            x: number(node, "xOffset"),
            language: node.attribute("lang").unwrap_or_default().to_owned(),
            readonly: flag("userReadOnly"),
            color: node
                .attribute("tabColourId")
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|&i| i < 5)
                .map_or(0, |n| n + 1),
            pinned: flag("tabPinned"),
            wrap: node.attribute("wordWrap").map(|_| flag("wordWrap")),
            marks: lines("Mark"),
            folds: lines("Fold"),
        })
    }
    fn write(&self, data: &mut String) {
        let flag = |value| if value { "yes" } else { "no" };
        let name = escaped(&platform::display(&self.path));
        let lang = escaped(&self.language);
        data.push_str(&format!(r#"<File filename="{name}" firstVisibleLine="{}" xOffset="{}" startPos="{}" endPos="{}" lang="{lang}" userReadOnly="{}" tabColourId="{}" tabPinned="{}""#,self.first,self.x,self.anchor,self.cursor,flag(self.readonly),self.color as i32-1,flag(self.pinned)));
        if let Some(wrap) = self.wrap {
            data.push_str(&format!(r#" wordWrap="{}""#, flag(wrap)));
        }
        if self.marks.is_empty() && self.folds.is_empty() {
            data.push_str(" />\n");
            return;
        }
        data.push_str(">\n");
        for (tag, lines) in [("Mark", &self.marks), ("Fold", &self.folds)] {
            for line in lines {
                data.push_str(&format!("<{tag} line=\"{line}\" />\n"));
            }
        }
        data.push_str("</File>\n");
    }
}
impl Layout {
    pub fn parse(text: &str) -> Result<Self> {
        let document = roxmltree::Document::parse(text)?;
        let session = document.descendants().find(|n| n.has_tag_name("Session")).context("Missing session")?;
        let mut layout = Self { right: number(session, "activeView") == 1, ..Default::default() };
        for (i, tag) in ["mainView", "subView"].into_iter().enumerate() {
            let Some(node) = session.children().find(|n| n.has_tag_name(tag)) else { continue };
            layout.selected[i] = number(node, "activeIndex");
            for child in node.children().filter(|n| n.has_tag_name("File")) {
                let entry = Entry::parse(child)?;
                if !entry.path.as_os_str().is_empty() {
                    layout.views[i].push(entry)
                }
            }
        }
        Ok(layout)
    }
    pub fn active(&self) -> Option<&PathBuf> {
        let i = usize::from(self.right);
        Some(&self.views[i].get(self.selected[i])?.path)
    }
    pub fn xml(&self) -> String {
        let mut data = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<RustpadPlus>\n<Session activeView=\"{}\">\n",
            usize::from(self.right)
        );
        for (i, tag) in ["mainView", "subView"].into_iter().enumerate() {
            data.push_str(&format!("<{tag} activeIndex=\"{}\">\n", self.selected[i]));
            for entry in &self.views[i] {
                entry.write(&mut data)
            }
            data.push_str(&format!("</{tag}>\n"));
        }
        data.push_str("</Session>\n</RustpadPlus>\n");
        data
    }
}
