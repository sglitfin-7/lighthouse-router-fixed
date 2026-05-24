use std::collections::{HashSet, VecDeque};

use crate::models::Pool;
use crate::router::graph::Graph;

#[derive(Debug, Clone)]
pub struct Cycle {
    pub path: Vec<Pool>,
    pub profit: f64,
}

pub struct Router {
    pub graph: Graph,
}

impl Router {
    pub fn new() -> Self {
        Self {
            graph: Graph::new(),
        }
    }

    pub fn add_pool(&mut self, pool: Pool) {
        self.graph.add_pool(pool);
    }

    pub fn find_cycles(&self, start: &str, amount_in: f64) -> Vec<Cycle> {
        let mut cycles = Vec::new();
        let mut queue = VecDeque::new();

        queue.push_back((start.to_string(), amount_in, Vec::<Pool>::new()));

        while let Some((current_token, current_amount, path)) = queue.pop_front() {
            if let Some(neighbors) = self.graph.neighbors(&current_token) {
                for pool in neighbors {
                    let mut new_path = path.clone();

                    if new_path.iter().any(|p| p.token_in.address == pool.token_in.address
                        && p.token_out.address == pool.token_out.address)
                    {
                        continue;
                    }

                    if let Some(out_amount) = pool.quote(current_amount) {
                        new_path.push(pool.clone());

                        if pool.token_out.address == start {
                            let profit = out_amount - amount_in;
                            cycles.push(Cycle {
                                path: new_path.clone(),
                                profit,
                            });
                        } else {
                            queue.push_back((
                                pool.token_out.address.clone(),
                                out_amount,
                                new_path,
                            ));
                        }
                    }
                }
            }
        }

        cycles
    }
}
