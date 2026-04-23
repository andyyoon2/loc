use ignore::{WalkBuilder, WalkState};

fn main() {
    run()
    // for result in Walk::new("./") {
    //     match result {
    //         Ok(entry) => println!("{}", entry.path().display()),
    //         Err(err) => println!("Error: {}", err),
    //     }
    // }
}

fn run() {
    WalkBuilder::new("./").build_parallel().run(|| {
        Box::new(|entry_result| {
            if let Ok(entry) = entry_result {
                println!("{}", entry.path().display());
            }
            WalkState::Continue
        })
    });
}
