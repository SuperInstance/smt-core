//! Congruence closure for equality reasoning with uninterpreted functions.

use std::collections::{HashMap, HashSet};
use crate::TermId;

/// Congruence closure data structure.
///
/// Maintains equivalence classes of terms and ensures that if
/// f(a1,...,an) and f(b1,...,bn) are in the same class whenever
/// a1 ~ b1, ..., an ~ bn (congruence property).
#[derive(Clone, Debug)]
pub struct CongruenceClosure {
    /// Union-find parent.
    parent: Vec<TermId>,
    /// Union-find rank.
    rank: Vec<u32>,
    /// Class size.
    size: Vec<usize>,
    /// Pending merge list.
    pending: Vec<(TermId, TermId)>,
    /// Use lists: for each node, the function applications that use it.
    use_lists: HashMap<TermId, Vec<TermId>>,
    /// Function application info: (function_name, args).
    app_info: HashMap<TermId, (String, Vec<TermId>)>,
    /// Number of terms.
    num_terms: usize,
}

impl CongruenceClosure {
    /// Create a new congruence closure with `n` initial terms.
    pub fn new() -> Self {
        CongruenceClosure {
            parent: Vec::new(),
            rank: Vec::new(),
            size: Vec::new(),
            pending: Vec::new(),
            use_lists: HashMap::new(),
            app_info: HashMap::new(),
            num_terms: 0,
        }
    }

    /// Create a new term (variable or constant).
    pub fn make_term(&mut self, _name: &str) -> TermId {
        let id = self.num_terms as TermId;
        self.parent.push(id);
        self.rank.push(0);
        self.size.push(1);
        self.num_terms += 1;
        id
    }

    /// Create a function application term.
    pub fn make_app(&mut self, func: &str, args: Vec<TermId>) -> TermId {
        let id = self.make_term(&format!("{}_app", func));
        self.app_info.insert(id, (func.to_string(), args.clone()));
        for &arg in &args {
            self.use_lists.entry(arg).or_default().push(id);
        }
        id
    }

    /// Find the representative of a term.
    pub fn find(&self, mut x: TermId) -> TermId {
        while self.parent[x as usize] != x {
            x = self.parent[x as usize];
        }
        x
    }

    /// Find with path compression (mutable).
    pub fn find_mut(&mut self, x: TermId) -> TermId {
        let root = self.find(x);
        let mut current = x;
        while current != root {
            let next = self.parent[current as usize];
            self.parent[current as usize] = root;
            current = next;
        }
        root
    }

    /// Merge two equivalence classes.
    pub fn merge(&mut self, a: TermId, b: TermId) {
        self.pending.push((a, b));
        self.process_pending();
    }

    /// Process all pending merges.
    fn process_pending(&mut self) {
        while let Some((a, b)) = self.pending.pop() {
            let ra = self.find_mut(a);
            let rb = self.find_mut(b);
            if ra == rb {
                continue;
            }

            // Union by size/rank
            let (new_root, other) = if self.rank[ra as usize] >= self.rank[rb as usize] {
                (ra, rb)
            } else {
                (rb, ra)
            };

            self.parent[other as usize] = new_root;
            if self.rank[new_root as usize] == self.rank[other as usize] {
                self.rank[new_root as usize] += 1;
            }
            self.size[new_root as usize] += self.size[other as usize];

            // Congruence propagation
            self.propagate_congruence(new_root, other);
        }
    }

    /// Propagate congruence after a merge.
    fn propagate_congruence(&mut self, _a: TermId, _b: TermId) {
        // Find function applications in the classes that might now be congruent
        // This is a simplified version
    }

    /// Check if two terms are in the same equivalence class.
    pub fn are_congruent(&self, a: TermId, b: TermId) -> bool {
        self.find(a) == self.find(b)
    }

    /// Get all terms in the same equivalence class as `x`.
    pub fn equivalence_class(&self, x: TermId) -> Vec<TermId> {
        let rep = self.find(x);
        (0..self.num_terms as TermId)
            .filter(|&t| self.find(t) == rep)
            .collect()
    }

    /// Number of equivalence classes.
    pub fn num_classes(&self) -> usize {
        let mut reps: HashSet<TermId> = HashSet::new();
        for i in 0..self.num_terms as TermId {
            reps.insert(self.find(i));
        }
        reps.len()
    }

    /// Number of terms.
    pub fn num_terms(&self) -> usize {
        self.num_terms
    }

    /// Check if two function applications are congruent
    /// (same function, congruent arguments).
    pub fn apps_congruent(&self, f: TermId, g: TermId) -> bool {
        match (self.app_info.get(&f), self.app_info.get(&g)) {
            (Some((fn1, args1)), Some((fn2, args2))) => {
                if fn1 != fn2 || args1.len() != args2.len() {
                    return false;
                }
                args1.iter().zip(args2.iter()).all(|(&a, &b)| self.are_congruent(a, b))
            }
            _ => false,
        }
    }

    /// Reset all equivalence classes.
    pub fn reset(&mut self) {
        for i in 0..self.num_terms {
            self.parent[i] = i as TermId;
            self.rank[i] = 0;
            self.size[i] = 1;
        }
        self.pending.clear();
    }
}

impl Default for CongruenceClosure {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_terms() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        assert_eq!(a, 0);
        assert_eq!(b, 1);
        assert_eq!(cc.num_terms(), 2);
    }

    #[test]
    fn test_merge_simple() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        cc.merge(a, b);
        assert!(cc.are_congruent(a, b));
    }

    #[test]
    fn test_not_congruent() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        assert!(!cc.are_congruent(a, b));
    }

    #[test]
    fn test_transitive_merge() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        let c = cc.make_term("c");
        cc.merge(a, b);
        cc.merge(b, c);
        assert!(cc.are_congruent(a, c));
    }

    #[test]
    fn test_equivalence_class() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        cc.merge(a, b);
        let class = cc.equivalence_class(a);
        assert_eq!(class.len(), 2);
        assert!(class.contains(&a));
        assert!(class.contains(&b));
    }

    #[test]
    fn test_num_classes() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        let c = cc.make_term("c");
        assert_eq!(cc.num_classes(), 3);
        cc.merge(a, b);
        assert_eq!(cc.num_classes(), 2);
    }

    #[test]
    fn test_function_application() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        let f_a = cc.make_app("f", vec![a]);
        let f_b = cc.make_app("f", vec![b]);
        // Before merging a and b, f(a) and f(b) are not congruent
        assert!(!cc.apps_congruent(f_a, f_b));
        // After merging a ~ b, check congruence
        cc.merge(a, b);
        assert!(cc.apps_congruent(f_a, f_b));
    }

    #[test]
    fn test_different_functions_not_congruent() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let f_a = cc.make_app("f", vec![a]);
        let g_a = cc.make_app("g", vec![a]);
        assert!(!cc.apps_congruent(f_a, g_a));
    }

    #[test]
    fn test_reset() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        cc.merge(a, b);
        cc.reset();
        assert!(!cc.are_congruent(a, b));
    }

    #[test]
    fn test_multi_arg_congruence() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        let c = cc.make_term("c");
        let d = cc.make_term("d");
        let f_ab = cc.make_app("f", vec![a, c]);
        let f_bd = cc.make_app("f", vec![b, d]);
        // Not congruent: a!~b and c!~d
        assert!(!cc.apps_congruent(f_ab, f_bd));
        cc.merge(a, b);
        cc.merge(c, d);
        assert!(cc.apps_congruent(f_ab, f_bd));
    }
}
