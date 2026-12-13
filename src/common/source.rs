//! Reads the files of a Power Platform solution from a `.zip` export
//! or from a folder that `pac solution unpack` made.

use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

/// All files of a solution, by their path inside the package
/// (forward slashes, as in the zip file).
pub struct SolutionFiles {
    files: BTreeMap<String, Vec<u8>>,
    /// File names in the order of the zip archive (sorted for a folder).
    order: Vec<String>,
}

impl SolutionFiles {
    pub fn open(path: &Path) -> Result<Self> {
        let (files, order) = if path.is_dir() {
            let f = read_folder(path)?;
            let o = f.keys().cloned().collect();
            (f, o)
        } else {
            read_zip(path)?
        };
        let mut sf = SolutionFiles { files, order };
        sf.normalise_unpacked_layout();
        if sf.get("solution.xml").is_none() {
            bail!(
                "{} is not a solution package: solution.xml is missing",
                path.display()
            );
        }
        Ok(sf)
    }

    /// `pac solution unpack` puts solution.xml and customizations.xml
    /// into an `Other/` folder. Move them to the root, as in a zip export.
    fn normalise_unpacked_layout(&mut self) {
        for name in ["solution.xml", "customizations.xml"] {
            if self.get(name).is_some() {
                continue;
            }
            let key = self
                .files
                .keys()
                .find(|k| k.to_lowercase() == format!("other/{name}"))
                .cloned();
            if let Some(key) = key {
                let data = self.files.remove(&key).unwrap();
                self.files.insert(name.to_string(), data);
            }
        }
    }

    /// Case-insensitive file lookup.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        let lower = name.to_lowercase();
        self.files
            .iter()
            .find(|(k, _)| k.to_lowercase() == lower)
            .map(|(_, v)| v.as_slice())
    }

    pub fn get_text(&self, name: &str) -> Option<String> {
        self.get(name).map(bytes_to_string)
    }

    /// All file names in the package.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Files under `folder` whose name ends with `suffix` (both case-insensitive).
    pub fn find(&self, folder: &str, suffix: &str) -> Vec<(&str, &[u8])> {
        let folder = folder.to_lowercase();
        let suffix = suffix.to_lowercase();
        self.files
            .iter()
            .filter(|(k, _)| {
                let l = k.to_lowercase();
                l.starts_with(&folder) && l.ends_with(&suffix)
            })
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect()
    }
}

impl SolutionFiles {
    /// As `find`, but in the order of the zip archive, as .NET's
    /// ZipArchive.Entries (ZipHelper.getFilesInPathFromZip): case-sensitive
    /// folder prefix, name ends with `suffix`.
    pub fn find_ordered(&self, folder: &str, suffix: &str) -> Vec<(&str, &[u8])> {
        self.order
            .iter()
            .filter(|k| k.starts_with(folder) && k.ends_with(suffix))
            .filter_map(|k| self.files.get_key_value(k))
            .map(|(k, v)| (k.as_str(), v.as_slice()))
            .collect()
    }
}

pub fn bytes_to_string(b: &[u8]) -> String {
    let s = String::from_utf8_lossy(b);
    s.trim_start_matches('\u{feff}').to_string()
}

type Files = (BTreeMap<String, Vec<u8>>, Vec<String>);

fn read_zip(path: &Path) -> Result<Files> {
    let file = fs::File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("file is not a valid zip archive")?;
    let mut files = BTreeMap::new();
    let mut order = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name().replace('\\', "/");
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf)?;
        order.push(name.clone());
        files.insert(name, buf);
    }
    Ok((files, order))
}

fn read_folder(root: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel = p
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            files.insert(rel, fs::read(&p)?);
        }
    }
    Ok(files)
}
