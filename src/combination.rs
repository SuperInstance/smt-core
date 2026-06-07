//! Theory combination using Nelson-Oppen method.

use crate::{TermId, Theory, TheoryResult};
use std::collections::{HashMap, HashSet};

/// Result of theory combination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CombinationResult {
    /// All theories agree: satisfiable.
    Sat,
    /// At least one theory found a conflict.
    Unsat,
    /// Equalities propagated between theories.
    Propagated(Vec<(TermId, TermId)>),
}

/// Nelson-Oppen style theory combinator.
///
/// Manages multiple theory solvers and exchanges equalities between them.
#[derive(Clone, Debug)]
pub struct TheoryCombinator {
    /// Shared equalities to propagate to all theories.
    shared_equalities: Vec<(TermId, TermId)>,
    /// Shared disequalities.
    shared_disequalities: Vec<(TermId, TermId)>,
    /// Interface variables: variables shared between theories.
    interface_vars: HashSet<TermId>,
    /// Number of propagation rounds.
    max_rounds: usize,
}

impl TheoryCombinator {
    /// Create a new theory combinator.
    pub fn new() -> Self {
        TheoryCombinator {
            shared_equalities: Vec::new(),
            shared_disequalities: Vec::new(),
            interface_vars: HashSet::new(),
            max_rounds: 100,
        }
    }

    /// Set the maximum number of propagation rounds.
    pub fn with_max_rounds(mut self, n: usize) -> Self {
        self.max_rounds = n;
        self
    }

    /// Add a shared equality.
    pub fn add_equality(&mut self, a: TermId, b: TermId) {
        self.shared_equalities.push((a, b));
    }

    /// Add a shared disequality.
    pub fn add_disequality(&mut self, a: TermId, b: TermId) {
        self.shared_disequalities.push((a, b));
    }

    /// Register an interface variable (shared between theories).
    pub fn add_interface_var(&mut self, v: TermId) {
        self.interface_vars.insert(v);
    }

    /// Check all theories and propagate equalities between them.
    ///
    /// Takes a slice of theory solvers and iterates:
    /// 1. Assert all shared equalities/disequalities to each theory
    /// 2. Check each theory
    /// 3. Propagate any new equalities to other theories
    /// 4. Repeat until fixed point or conflict
    pub fn check(&mut self, theories: &mut [Box<dyn Theory>]) -> CombinationResult {
        let mut propagated: Vec<(TermId, TermId)> = self.shared_equalities.clone();

        for _ in 0..self.max_rounds {
            let mut new_propagated = Vec::new();

            for theory in theories.iter_mut() {
                // Assert all propagated equalities
                for &(a, b) in &propagated {
                    theory.assert_equality(a, b);
                }
                for &(a, b) in &self.shared_disequalities {
                    theory.assert_disequality(a, b);
                }

                // Check this theory
                match theory.check() {
                    TheoryResult::Inconsistent => {
                        return CombinationResult::Unsat;
                    }
                    TheoryResult::Propagated(eq_pairs) => {
                        for (a, b, is_eq) in eq_pairs {
                            if is_eq {
                                new_propagated.push((a, b));
                            }
                        }
                    }
                    TheoryResult::Consistent => {}
                }
            }

            if new_propagated.is_empty() {
                return CombinationResult::Sat;
            }

            propagated.extend(new_propagated.clone());
        }

        CombinationResult::Sat
    }

    /// Simple equality propagation between two sets of equalities.
    /// Returns any new equalities that can be derived.
    pub fn propagate_equalities(
        &self,
        eqs1: &[(TermId, TermId)],
        eqs2: &[(TermId, TermId)],
    ) -> Vec<(TermId, TermId)> {
        // Build union-find for each set
        let mut uf1 = HashMap::new();
        for &(a, b) in eqs1 {
            let rep_a = *uf1.entry(a).or_insert(a);
            let rep_b = *uf1.entry(b).or_insert(b);
            for (_k, v) in uf1.iter_mut() {
                if *v == rep_b {
                    *v = rep_a;
                }
            }
            uf1.entry(b).and_modify(|v| *v = rep_a).or_insert(rep_a);
        }

        let mut new_eqs = Vec::new();
        for &(a, b) in eqs2 {
            let rep_a = uf1.get(&a).copied().unwrap_or(a);
            let rep_b = uf1.get(&b).copied().unwrap_or(b);
            if rep_a == rep_b {
                // This equality is already implied by eqs1
            } else {
                new_eqs.push((a, b));
            }
        }
        new_eqs
    }

    /// Get the shared equalities.
    pub fn equalities(&self) -> &[(TermId, TermId)] {
        &self.shared_equalities
    }

    /// Get the interface variables.
    pub fn interface_vars(&self) -> &HashSet<TermId> {
        &self.interface_vars
    }
}

impl Default for TheoryCombinator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theory::EqualityTheory;

    #[test]
    fn test_combinator_creation() {
        let comb = TheoryCombinator::new();
        assert!(comb.shared_equalities.is_empty());
    }

    #[test]
    fn test_add_equality() {
        let mut comb = TheoryCombinator::new();
        comb.add_equality(0, 1);
        assert_eq!(comb.equalities().len(), 1);
    }

    #[test]
    fn test_interface_vars() {
        let mut comb = TheoryCombinator::new();
        comb.add_interface_var(0);
        comb.add_interface_var(1);
        assert_eq!(comb.interface_vars().len(), 2);
    }

    #[test]
    fn test_sat_combination() {
        let mut comb = TheoryCombinator::new();
        comb.add_equality(0, 1);
        let th1: Box<dyn Theory> = Box::new(EqualityTheory::new(3));
        let th2: Box<dyn Theory> = Box::new(EqualityTheory::new(3));
        let result = comb.check(&mut [th1, th2]);
        assert_eq!(result, CombinationResult::Sat);
    }

    #[test]
    fn test_unsat_combination() {
        let mut comb = TheoryCombinator::new();
        comb.add_equality(0, 1);
        comb.add_disequality(0, 1);
        let th: Box<dyn Theory> = Box::new(EqualityTheory::new(2));
        let result = comb.check(&mut [th]);
        assert_eq!(result, CombinationResult::Unsat);
    }

    #[test]
    fn test_propagate_equalities() {
        let comb = TheoryCombinator::new();
        let eqs1 = vec![(0u32, 1u32), (1u32, 2u32)];
        let eqs2 = vec![(0u32, 2u32)]; // already implied
        let new = comb.propagate_equalities(&eqs1, &eqs2);
        assert!(new.is_empty());
    }

    #[test]
    fn test_max_rounds() {
        let comb = TheoryCombinator::new().with_max_rounds(10);
        assert_eq!(comb.max_rounds, 10);
    }
}
