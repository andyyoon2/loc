use anyhow::{Result, anyhow};
use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, ErrorKind},
    path::Path,
    sync::{
        self, Arc, LazyLock, Mutex,
        mpsc::{SendError, Sender},
    },
};

static FILETYPE_LABELS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    HashMap::from([
        ("css", "CSS"),
        ("html", "HTML"),
        ("ipynb", "Jupyter Notebook"),
        ("js", "JavaScript"),
        ("json", "JSON"),
        ("jsx", "JavaScript"),
        ("md", "Markdown"),
        ("py", "Python"),
        ("rs", "Rust"),
        ("tf", "HCL"),
        ("tfvars", "HCL"),
        ("toml", "TOML"),
        ("ts", "TypeScript"),
        ("tsx", "TypeScript"),
        ("yaml", "YAML"),
    ])
});

/// Maps file type -> LOC
#[derive(Debug)]
pub struct CountStats(pub HashMap<&'static str, u32>);

impl CountStats {
    pub fn new() -> Self {
        let map = HashMap::new();
        CountStats(map)
    }
}

// pub fn count(path: &Path, stats: Arc<Mutex<CountStats>>) -> io::Result<()> {
pub fn count(path: &Path, tx: &Sender<(&'static str, u32)>) -> Result<()> {
    let label = get_filetype_label(path).ok_or(anyhow!("Filetype not supported"))?;

    // Count lines
    let bytes = fs::read(path)?;
    let mut count = 0;
    for _ in io::Cursor::new(bytes).lines() {
        count += 1;
    }
    // println!("{} ({}): {}", path.display(), label, count);

    // // Save the count
    // let stats = &mut stats.lock().unwrap().0; // TODO: Don't panic
    // let curr_count = stats.get(&label).unwrap_or(&0);
    // stats.insert(&label, *curr_count + count);

    tx.send((label, count))?;

    Ok(())
}

// TODO Improve module organization
fn get_filetype_label(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?;
    // println!("Path:{}, Extension:{}", path.display(), ext);
    if FILETYPE_LABELS.contains_key(ext) {
        return FILETYPE_LABELS.get(ext).copied();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        // let result = add(2, 2);
        // assert_eq!(result, 4);
    }
}
