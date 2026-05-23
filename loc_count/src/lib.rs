use anyhow::{Result, anyhow};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, BufRead, BufReader, ErrorKind, Read},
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

pub fn count_lines<R: Read>(mut reader: R) -> io::Result<u64> {
    let mut buf = [0u8; 64 * 1024];
    let mut lines = 0u64;
    let mut file_has_contents = false;
    let mut is_last_byte_newline = false;

    // Count number of newlines in the file
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }

        file_has_contents = true;
        lines += buf[..n].iter().filter(|&&b| b == b'\n').count() as u64;
        is_last_byte_newline = buf[n - 1] == b'\n';
    }

    // Account for files not ending in newline
    if file_has_contents && !is_last_byte_newline {
        lines += 1;
    }

    Ok(lines)
}

// pub fn count(path: &Path, stats: Arc<Mutex<CountStats>>) -> io::Result<()> {
pub fn count(path: &Path, tx: &Sender<(&'static str, u64)>) -> Result<()> {
    let label = get_filetype_label(path).ok_or(anyhow!("Filetype not supported"))?;
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let count = count_lines(reader)?;

    // // Count lines
    // let bytes = fs::read(path)?;
    // let mut count = 0;
    // for _ in io::Cursor::new(bytes).lines() {
    //     count += 1;
    // }
    // // println!("{} ({}): {}", path.display(), label, count);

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
    use std::io::Cursor;

    fn count(input: &[u8]) -> u64 {
        count_lines(Cursor::new(input)).unwrap()
    }

    #[test]
    fn counts_zero_for_empty_input() {
        assert_eq!(count(b""), 0);
    }

    #[test]
    fn counts_multiple_lines() {
        assert_eq!(count(b"1\n2\n3"), 3);
    }

    #[test]
    fn counts_ending_line_without_trailing_newline() {
        assert_eq!(count(b"one"), 1);
    }

    #[test]
    fn counts_ending_line_with_trailing_newline() {
        assert_eq!(count(b"one\n"), 1);
    }

    #[test]
    fn does_not_overcount_lines_on_multiple_buffer_reads() {
        let mut vec = vec![b'\n'; 64 * 1024];
        vec.extend(b"\n");
        assert_eq!(count(&vec), 64 * 1024 + 1);
    }
}
