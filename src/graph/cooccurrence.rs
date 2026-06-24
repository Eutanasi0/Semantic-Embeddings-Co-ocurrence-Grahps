use std::collections::HashMap;

pub struct CoOccurrenceGraph {
    pub edges: HashMap<String, Vec<String>>,
}

impl CoOccurrenceGraph {

    pub fn new() -> Self {
        Self {
            edges: HashMap::new(),
        }
    }

    pub fn add_relation(
        &mut self,
        word1: &str,
        word2: &str,
    ) {

        self.edges
            .entry(word1.to_string())
            .or_default()
            .push(word2.to_string());

    }

    pub fn neighbors(
        &self,
        word: &str,
    ) {

        if let Some(list) =
            self.edges.get(word)
        {
            println!("{:?}", list);
        }

    }

    pub fn degree(
        &self,
        word: &str,
    ) -> usize {

        self.edges
            .get(word)
            .map(|v| v.len())
            .unwrap_or(0)

    }


}
