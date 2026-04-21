use ignore::Walk;
use loc_cli::add;

fn main() {
    for result in Walk::new("./") {
        match result {
            Ok(entry) => println!("{}", entry.path().display()),
            Err(err) => println!("Error: {}", err),
        }
    }
}
