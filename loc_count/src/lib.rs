use std::collections::HashMap;

#[derive(Debug)]
struct FileMapping(HashMap<String, String>);

impl FileMapping {
    // TODO: Improve this
    pub fn new() -> Self {
        let mut map = HashMap::new();
        map.insert(".py".to_string(), "Python".to_string());
        map.insert(".js".to_string(), "JavaScript".to_string());
        map.insert(".jsx".to_string(), "JavaScript".to_string());
        map.insert(".ts".to_string(), "TypeScript".to_string());
        map.insert(".tsx".to_string(), "TypeScript".to_string());
        map.insert(".md".to_string(), "Markdown".to_string());
        FileMapping(map)
    }
}

// Maps file type -> LOC
#[derive(Debug)]
pub struct CountStats(pub HashMap<String, u64>);

impl CountStats {
    pub fn new() -> Self {
        let map = HashMap::new();
        CountStats(map)
    }
}

pub fn count() {}

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
