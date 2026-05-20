use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc},
};

use ignore::{WalkBuilder, WalkState};
use loc_cli::parse;
use loc_count::{CountStats, count};

fn main() {
    let args = parse();
    run(args.path)
}

fn run(path: Option<String>) {
    let path = path.unwrap_or("./".to_string());
    // let stats = Arc::new(Mutex::new(CountStats::new()));
    let mut stats: HashMap<&'static str, u64> = HashMap::new();
    let (tx, rx) = mpsc::channel();

    WalkBuilder::new(&path)
        .current_dir(&path)
        .build_parallel()
        .run(|| {
            // let stats = Arc::clone(&stats);
            let tx = tx.clone();
            Box::new(move |entry_result| {
                if let Ok(entry) = entry_result {
                    // println!("{}", entry.path().display());
                    // TODO: Use the Result?
                    // let _ = count(entry.path(), Arc::clone(&stats));
                    // match count(entry.path(), Arc::clone(&stats)) {
                    //     Ok(_) => {}
                    //     Err(err) => println!("{}", err),
                    // }
                    let _ = count(entry.path(), &tx);
                }
                WalkState::Continue
            })
        });

    drop(tx);
    // println!("Dropped original tx");
    for (label, count) in rx {
        // println!("Got {:?}", (label, count));
        let curr_count = stats.get(label).unwrap_or(&0);
        stats.insert(&label, curr_count + count);
    }

    for (key, val) in stats.iter() {
        println!("{}: {}", key, val);
    }
}
