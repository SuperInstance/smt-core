//! Theory solver interface and basic theory implementations.

use crate::{Sort, TermId};
use std::collections::HashMap;

/// Result from a theory solver.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TheoryResult {
    /// The theory is consistent with current assertions.
    Consistent,
    /// The theory is inconsistent (conflict).
    Inconsistent,
    /// New equalities or disequalities propagated.
    Propagated(Vec<(TermId, TermId, bool)>),
}

/// Trait for theory solvers.
pub trait Theory {
    /// Name of this theory.
    fn name(&self) -> &str;

    /// Sorts handled by this theory.
    fn sorts(&self) -> Vec<Sort>;

    /// Assert an equality between two terms.
    fn assert_equality(&mut self, a: TermId, b: TermId);

    /// Assert a disequality between two terms.
    fn assert_disequality(&mut self, a: TermId, b: TermId);

    /// Check consistency of the current set of assertions.
    fn check(&mut self) -> TheoryResult;

    /// Get the current equalities.
    fn equalities(&self) -> &Vec<(TermId, TermId)>;

    /// Get the current disequalities.
    fn disequalities(&self) -> &Vec<(TermId, TermId)>;

    /// Reset the solver state.
    fn reset(&mut self);

    /// Explain why two terms are equal (path in the equality graph).
    fn explain_equality(&self, a: TermId, b: TermId) -> Option<Vec<(TermId, TermId)>>;
}

/// A basic equality theory solver using union-find.
#[derive(Clone, Debug)]
pub struct EqualityTheory {
    /// Parent array for union-find.
    parent: Vec<TermId>,
    /// Rank for union-find optimization.
    rank: Vec<u32>,
    /// Asserted equalities.
    equalities: Vec<(TermId, TermId)>,
    /// Asserted disequalities.
    disequalities: Vec<(TermId, TermId)>,
    /// Number of terms.
    num_terms: usize,
}

impl EqualityTheory {
    /// Create a new equality theory solver with `n` terms.
    pub fn new(n: usize) -> Self {
        EqualityTheory {
            parent: (0..n as u32).collect(),
            rank: vec![0; n],
            equalities: Vec::new(),
            disequalities: Vec::new(),
            num_terms: n,
        }
    }

    /// Find the representative of a term (with path compression).
    pub fn find(&mut self, x: TermId) -> TermId {
        if self.parent[x as usize] == x {
            x
        } else {
            let root = self.find(self.parent[x as usize]);
            self.parent[x as usize] = root;
            root
        }
    }

    /// Find without mutation (for read-only contexts).
    pub fn find_immutable(&self, mut x: TermId) -> TermId {
        while self.parent[x as usize] != x {
            x = self.parent[x as usize];
        }
        x
    }

    /// Merge two equivalence classes.
    pub fn union(&mut self, a: TermId, b: TermId) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return;
        }
        if self.rank[ra as usize] < self.rank[rb as usize] {
            self.parent[ra as usize] = rb;
        } else if self.rank[ra as usize] > self.rank[rb as usize] {
            self.parent[rb as usize] = ra;
        } else {
            self.parent[rb as usize] = ra;
            self.rank[ra as usize] += 1;
        }
    }

    /// Check if two terms are in the same equivalence class.
    pub fn are_equal(&mut self, a: TermId, b: TermId) -> bool {
        self.find(a) == self.find(b)
    }
}

impl Theory for EqualityTheory {
    fn name(&self) -> &str {
        "Equality"
    }

    fn sorts(&self) -> Vec<Sort> {
        vec![Sort::Uninterpreted("Any".to_string())]
    }

    fn assert_equality(&mut self, a: TermId, b: TermId) {
        self.equalities.push((a, b));
        self.union(a, b);
    }

    fn assert_disequality(&mut self, a: TermId, b: TermId) {
        self.disequalities.push((a, b));
    }

    fn check(&mut self) -> TheoryResult {
        let diseqs = self.disequalities.clone();
        for (a, b) in diseqs {
            if self.are_equal(a, b) {
                return TheoryResult::Inconsistent;
            }
        }
        TheoryResult::Consistent
    }

    fn equalities(&self) -> &Vec<(TermId, TermId)> {
        &self.equalities
    }

    fn disequalities(&self) -> &Vec<(TermId, TermId)> {
        &self.disequalities
    }

    fn reset(&mut self) {
        self.parent = (0..self.num_terms as u32).collect();
        self.rank = vec![0; self.num_terms];
        self.equalities.clear();
        self.disequalities.clear();
    }

    fn explain_equality(&self, a: TermId, b: TermId) -> Option<Vec<(TermId, TermId)>> {
        if self.find_immutable(a) == self.find_immutable(b) {
            // Find a path of equalities connecting a and b
            // Simplified: return all equalities as explanation
            Some(self.equalities.clone())
        } else {
            None
        }
    }
}

/// A basic integer arithmetic theory (difference logic subset).
#[derive(Clone, Debug)]
pub struct ArithmeticTheory {
    /// Difference bounds: bounds[x][y] = c means x - y <= c
    bounds: HashMap<TermId, HashMap<TermId, i64>>,
    equalities: Vec<(TermId, TermId)>,
    disequalities: Vec<(TermId, TermId)>,
}

impl ArithmeticTheory {
    /// Create a new arithmetic theory solver.
    pub fn new() -> Self {
        ArithmeticTheory {
            bounds: HashMap::new(),
            equalities: Vec::new(),
            disequalities: Vec::new(),
        }
    }

    /// Add a difference constraint: `a - b <= c`.
    pub fn add_diff_bound(&mut self, a: TermId, b: TermId, c: i64) {
        self.bounds
            .entry(a)
            .or_default()
            .entry(b)
            .and_modify(|existing| {
                if c < *existing {
                    *existing = c;
                }
            })
            .or_insert(c);
    }

    /// Check for negative cycles (Floyd-Warshall).
    fn has_negative_cycle(&self) -> bool {
        let mut nodes: std::collections::HashSet<TermId> = std::collections::HashSet::new();
        for (&a, map) in &self.bounds {
            nodes.insert(a);
            for &b in map.keys() {
                nodes.insert(b);
            }
        }
        let nodes: Vec<TermId> = nodes.into_iter().collect();
        let n = nodes.len();

        // Distances
        let mut dist = vec![vec![i64::MAX; n]; n];
        for i in 0..n {
            dist[i][i] = 0;
        }

        let node_idx: HashMap<TermId, usize> = nodes.iter().enumerate().map(|(i, &v)| (v, i)).collect();

        for (&a, map) in &self.bounds {
            for (&b, &c) in map {
                if let (Some(&i), Some(&j)) = (node_idx.get(&a), node_idx.get(&b)) {
                    dist[i][j] = dist[i][j].min(c);
                }
            }
        }

        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    if dist[i][k] != i64::MAX && dist[k][j] != i64::MAX {
                        let new_dist = dist[i][k].saturating_add(dist[k][j]);
                        if new_dist < dist[i][j] {
                            dist[i][j] = new_dist;
                        }
                    }
                }
            }
        }

        for i in 0..n {
            if dist[i][i] < 0 {
                return true;
            }
        }
        false
    }
}

impl Default for ArithmeticTheory {
    fn default() -> Self {
        Self::new()
    }
}

impl Theory for ArithmeticTheory {
    fn name(&self) -> &str {
        "Arithmetic"
    }

    fn sorts(&self) -> Vec<Sort> {
        vec![Sort::Int]
    }

    fn assert_equality(&mut self, a: TermId, b: TermId) {
        self.equalities.push((a, b));
        // a = b means a - b <= 0 and b - a <= 0
        self.add_diff_bound(a, b, 0);
        self.add_diff_bound(b, a, 0);
    }

    fn assert_disequality(&mut self, a: TermId, b: TermId) {
        self.disequalities.push((a, b));
    }

    fn check(&mut self) -> TheoryResult {
        if self.has_negative_cycle() {
            return TheoryResult::Inconsistent;
        }
        TheoryResult::Consistent
    }

    fn equalities(&self) -> &Vec<(TermId, TermId)> {
        &self.equalities
    }

    fn disequalities(&self) -> &Vec<(TermId, TermId)> {
        &self.disequalities
    }

    fn reset(&mut self) {
        self.bounds.clear();
        self.equalities.clear();
        self.disequalities.clear();
    }

    fn explain_equality(&self, _a: TermId, _b: TermId) -> Option<Vec<(TermId, TermId)>> {
        Some(self.equalities.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_equality_theory_consistent() {
        let mut th = EqualityTheory::new(3);
        th.assert_equality(0, 1);
        assert_eq!(th.check(), TheoryResult::Consistent);
    }

    #[test]
    fn test_equality_theory_inconsistent() {
        let mut th = EqualityTheory::new(3);
        th.assert_equality(0, 1);
        th.assert_disequality(0, 1);
        assert_eq!(th.check(), TheoryResult::Inconsistent);
    }

    #[test]
    fn test_equality_transitivity() {
        let mut th = EqualityTheory::new(3);
        th.assert_equality(0, 1);
        th.assert_equality(1, 2);
        assert!(th.are_equal(0, 2));
    }

    #[test]
    fn test_equality_explanation() {
        let mut th = EqualityTheory::new(3);
        th.assert_equality(0, 1);
        th.assert_equality(1, 2);
        let explanation = th.explain_equality(0, 2);
        assert!(explanation.is_some());
        assert_eq!(explanation.unwrap().len(), 2);
    }

    #[test]
    fn test_equality_reset() {
        let mut th = EqualityTheory::new(2);
        th.assert_equality(0, 1);
        th.reset();
        assert!(th.equalities.is_empty());
        assert!(th.disequalities.is_empty());
    }

    #[test]
    fn test_arithmetic_consistent() {
        let mut th = ArithmeticTheory::new();
        th.assert_equality(0, 1);
        assert_eq!(th.check(), TheoryResult::Consistent);
    }

    #[test]
    fn test_arithmetic_negative_cycle() {
        let mut th = ArithmeticTheory::new();
        // x - y <= -1, y - z <= -1, z - x <= -1
        th.add_diff_bound(0, 1, -1);
        th.add_diff_bound(1, 2, -1);
        th.add_diff_bound(2, 0, -1);
        assert_eq!(th.check(), TheoryResult::Inconsistent);
    }

    #[test]
    fn test_theory_name() {
        let eq_th = EqualityTheory::new(2);
        assert_eq!(eq_th.name(), "Equality");
        let arith_th = ArithmeticTheory::new();
        assert_eq!(arith_th.name(), "Arithmetic");
    }

    #[test]
    fn test_theory_sorts() {
        let eq_th = EqualityTheory::new(2);
        assert!(eq_th.sorts().contains(&Sort::Uninterpreted("Any".to_string())));
    }
}
