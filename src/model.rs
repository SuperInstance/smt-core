//! Model generation for satisfiable SMT formulas.

use crate::CongruenceClosure;
use crate::TermId;
use std::collections::HashMap;

/// A model mapping terms to values.
#[derive(Clone, Debug)]
pub struct Model {
    /// Boolean assignments.
    bool_vals: HashMap<TermId, bool>,
    /// Integer assignments.
    int_vals: HashMap<TermId, i64>,
    /// Uninterpreted sort assignments (representative element).
    uninterpreted_vals: HashMap<TermId, String>,
    /// Function interpretations: (func_name, args) -> result_term.
    func_interp: HashMap<(String, Vec<TermId>), TermId>,
}

impl Model {
    /// Create a new empty model.
    pub fn new() -> Self {
        Model {
            bool_vals: HashMap::new(),
            int_vals: HashMap::new(),
            uninterpreted_vals: HashMap::new(),
            func_interp: HashMap::new(),
        }
    }

    /// Assign a Boolean value to a term.
    pub fn assign_bool(&mut self, term: TermId, val: bool) {
        self.bool_vals.insert(term, val);
    }

    /// Assign an integer value to a term.
    pub fn assign_int(&mut self, term: TermId, val: i64) {
        self.int_vals.insert(term, val);
    }

    /// Assign an uninterpreted value to a term.
    pub fn assign_uninterpreted(&mut self, term: TermId, val: &str) {
        self.uninterpreted_vals.insert(term, val.to_string());
    }

    /// Set a function interpretation.
    pub fn set_func_interp(&mut self, func: &str, args: Vec<TermId>, result: TermId) {
        self.func_interp.insert((func.to_string(), args), result);
    }

    /// Get the Boolean value of a term.
    pub fn get_bool(&self, term: TermId) -> Option<bool> {
        self.bool_vals.get(&term).copied()
    }

    /// Get the integer value of a term.
    pub fn get_int(&self, term: TermId) -> Option<i64> {
        self.int_vals.get(&term).copied()
    }

    /// Get the uninterpreted value of a term.
    pub fn get_uninterpreted(&self, term: TermId) -> Option<&str> {
        self.uninterpreted_vals.get(&term).map(|s| s.as_str())
    }

    /// Get a function interpretation.
    pub fn get_func_interp(&self, func: &str, args: &[TermId]) -> Option<TermId> {
        self.func_interp.get(&(func.to_string(), args.to_vec())).copied()
    }

    /// Build a model from a congruence closure.
    pub fn from_congruence_closure(cc: &CongruenceClosure) -> Self {
        let mut model = Model::new();
        // For each equivalence class, assign a representative value
        let mut class_counter = 0u64;
        let mut assigned: HashMap<TermId, String> = HashMap::new();

        for i in 0..cc.num_terms() as TermId {
            let rep = cc.find(i);
            if let std::collections::hash_map::Entry::Vacant(e) = assigned.entry(rep) {
                e.insert(format!("c{}", class_counter));
                class_counter += 1;
            }
            let val = assigned[&rep].clone();
            model.assign_uninterpreted(i, &val);
        }

        model
    }

    /// Evaluate a term in this model.
    pub fn evaluate(&self, term: TermId) -> Option<String> {
        if let Some(b) = self.get_bool(term) {
            Some(format!("{}", b))
        } else if let Some(n) = self.get_int(term) {
            Some(format!("{}", n))
        } else { self.get_uninterpreted(term).map(|s| s.to_string()) }
    }

    /// Number of assigned terms.
    pub fn num_assignments(&self) -> usize {
        self.bool_vals.len() + self.int_vals.len() + self.uninterpreted_vals.len()
    }

    /// Check if a term is assigned.
    pub fn is_assigned(&self, term: TermId) -> bool {
        self.bool_vals.contains_key(&term)
            || self.int_vals.contains_key(&term)
            || self.uninterpreted_vals.contains_key(&term)
    }

    /// Pretty-print the model.
    pub fn display(&self) -> String {
        let mut lines = Vec::new();
        for (&term, &val) in &self.bool_vals {
            lines.push(format!("  t{} = {}", term, val));
        }
        for (&term, &val) in &self.int_vals {
            lines.push(format!("  t{} = {}", term, val));
        }
        for (&term, val) in &self.uninterpreted_vals {
            lines.push(format!("  t{} = {}", term, val));
        }
        lines.join("\n")
    }
}

impl Default for Model {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_model() {
        let model = Model::new();
        assert_eq!(model.num_assignments(), 0);
    }

    #[test]
    fn test_bool_assignment() {
        let mut model = Model::new();
        model.assign_bool(0, true);
        assert_eq!(model.get_bool(0), Some(true));
        assert!(model.is_assigned(0));
    }

    #[test]
    fn test_int_assignment() {
        let mut model = Model::new();
        model.assign_int(1, 42);
        assert_eq!(model.get_int(1), Some(42));
    }

    #[test]
    fn test_uninterpreted_assignment() {
        let mut model = Model::new();
        model.assign_uninterpreted(2, "elem_A");
        assert_eq!(model.get_uninterpreted(2), Some("elem_A"));
    }

    #[test]
    fn test_function_interpretation() {
        let mut model = Model::new();
        model.set_func_interp("f", vec![0, 1], 2);
        assert_eq!(model.get_func_interp("f", &[0, 1]), Some(2));
        assert_eq!(model.get_func_interp("f", &[0, 2]), None);
    }

    #[test]
    fn test_evaluate_term() {
        let mut model = Model::new();
        model.assign_bool(0, true);
        model.assign_int(1, 7);
        model.assign_uninterpreted(2, "a");
        assert_eq!(model.evaluate(0), Some("true".to_string()));
        assert_eq!(model.evaluate(1), Some("7".to_string()));
        assert_eq!(model.evaluate(2), Some("a".to_string()));
    }

    #[test]
    fn test_from_congruence_closure() {
        let mut cc = CongruenceClosure::new();
        let a = cc.make_term("a");
        let b = cc.make_term("b");
        cc.merge(a, b);
        let model = Model::from_congruence_closure(&cc);
        // a and b should have the same value
        assert_eq!(model.get_uninterpreted(a), model.get_uninterpreted(b));
    }

    #[test]
    fn test_display_model() {
        let mut model = Model::new();
        model.assign_bool(0, true);
        model.assign_int(1, 5);
        let s = model.display();
        assert!(s.contains("t0 = true"));
        assert!(s.contains("t1 = 5"));
    }
}
