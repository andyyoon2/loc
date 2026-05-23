use std::{collections::HashMap, sync::mpsc};

use ignore::{WalkBuilder, WalkState};
use loc_cli::parse;
use loc_count::{count, get_filetype_label};

fn main() {
    let args = parse();
    run(args.path)
}

fn run(path: Option<String>) {
    let path = path.unwrap_or("./".to_string());
    let mut stats: HashMap<String, u64> = HashMap::new();
    let (tx, rx) = mpsc::channel();

    WalkBuilder::new(&path)
        .current_dir(&path)
        .build_parallel()
        .run(|| {
            let tx = tx.clone();
            Box::new(move |entry_result| {
                if let Ok(entry) = entry_result
                    && let Some(file_type) = entry.file_type()
                    // Exclude dirs and symlinks
                    && file_type.is_file()
                {
                    let path = entry.into_path();
                    match count(&path) {
                        Ok(count) => {
                            if let Some(label) = get_filetype_label(
                                path.extension()
                                    .unwrap_or_default()
                                    .to_str()
                                    .unwrap_or("unknown"),
                            ) {
                                // TODO: Handle error
                                let _ = tx.send((label, count));
                            }
                        }
                        Err(err) => {
                            // TODO: Collect and report errors
                            eprintln!("Error reading file {}: {}", path.display(), err);
                        }
                    }
                }
                WalkState::Continue
            })
        });

    drop(tx);

    // Aggregate
    for (label, count) in rx {
        let curr_count = stats.get(&label).unwrap_or(&0);
        stats.insert(label, curr_count + count);
    }

    // Print results
    let mut entries: Vec<(&String, &u64)> = stats.iter().collect();
    entries.sort_by_key(|(_, v)| **v);
    for (key, val) in entries.iter().rev() {
        println!("{}: {}", key, val);
    }
}
