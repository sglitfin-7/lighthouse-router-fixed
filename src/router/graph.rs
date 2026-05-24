use std::collections::{HashMap, HashSet};

use crate::models::{Pool, Token};

#[derive(Debug)]
pub struct Graph {
    pub adjacency: HashMap<String, Vec<Pool>>,
    pub tokens: HashSet<String>,
}

impl Graph {
    pub fn new() -> Self {
        Self {
            adjacency: HashMap::new(),
            tokens: HashSet::new(),
        }
    }

    pub fn add_pool(&mut self, pool: Pool) {
        let key = pool.token_in.address.clone();

        self.tokens.insert(pool.token_in.address.clone());
        self.tokens.insert(pool.token_out.address.clone());

        self.adjacency
            .entry(key)
            .or_insert_with(Vec::new)
            .push(pool);
    }

    pub fn neighbors(&self, token: &str) -> Option<&Vec<Pool>> {
        self.adjacency.get(token)
    }
}
