use std::{collections::HashMap, sync::mpsc};

use ignore::{WalkBuilder, WalkState};
use loc_cli::parse;
use loc_count::count;

fn main() {
    let args = parse();
    run(args.path)
}

fn run(path: Option<String>) {
    let path = path.unwrap_or("./".to_string());
    let mut stats: HashMap<&'static str, u64> = HashMap::new();
    let (tx, rx) = mpsc::channel();

    WalkBuilder::new(&path)
        .current_dir(&path)
        .build_parallel()
        .run(|| {
            let tx = tx.clone();
            Box::new(move |entry_result| {
                if let Ok(entry) = entry_result {
                    let _ = count(entry.path(), &tx);
                }
                WalkState::Continue
            })
        });

    drop(tx);
    for (label, count) in rx {
        let curr_count = stats.get(label).unwrap_or(&0);
        stats.insert(label, curr_count + count);
    }

    for (key, val) in stats.iter() {
        println!("{}: {}", key, val);
    }
}
