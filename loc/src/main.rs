use std::sync::{Arc, Mutex};

use ignore::{WalkBuilder, WalkState};
use loc_cli::parse;
use loc_count::{CountStats, count};

fn main() {
    let args = parse();
    run(args.path)
}

fn run(path: Option<String>) {
    let path = path.unwrap_or("./".to_string());
    let stats = Arc::new(Mutex::new(CountStats::new()));

    WalkBuilder::new(&path)
        .current_dir(&path)
        .build_parallel()
        .run(|| {
            let stats = Arc::clone(&stats);
            Box::new(move |entry_result| {
                if let Ok(entry) = entry_result {
                    // println!("{}", entry.path().display());
                    // TODO: Use the Result?
                    let _ = count(entry.path(), Arc::clone(&stats));
                    // match count(entry.path(), Arc::clone(&stats)) {
                    //     Ok(_) => {}
                    //     Err(err) => println!("{}", err),
                    // }
                }
                WalkState::Continue
            })
        });

    for (key, val) in stats.lock().unwrap().0.iter() {
        println!("{}: {}", key, val);
    }
}
