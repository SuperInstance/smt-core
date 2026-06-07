//! Term representation for SMT formulas.

use std::fmt;

/// Unique identifier for a term.
pub type TermId = u32;

/// Sort (type) of a term.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Sort {
    /// Boolean sort.
    Bool,
    /// Integer sort.
    Int,
    /// Uninterpreted sort with a name.
    Uninterpreted(String),
}

/// A term in the SMT formula.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Term {
    /// A constant (e.g., true, false, integer literal).
    Const(ConstValue),
    /// A variable with a name and sort.
    Var { name: String, sort: Sort, id: TermId },
    /// A function application: f(args).
    App { func: String, args: Vec<TermId>, sort: Sort, id: TermId },
    /// Equality: a = b.
    Eq(TermId, TermId),
    /// Boolean connectives.
    Not(TermId),
    And(TermId, TermId),
    Or(TermId, TermId),
    /// Arithmetic operations.
    Add(TermId, TermId),
    Mul(TermId, TermId),
    /// Comparison.
    Lt(TermId, TermId),
}

/// Constant values.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ConstValue {
    Bool(bool),
    Int(i64),
}

impl Term {
    /// Create a Boolean variable.
    pub fn bool_var(name: &str, id: TermId) -> Self {
        Term::Var { name: name.to_string(), sort: Sort::Bool, id }
    }

    /// Create an integer variable.
    pub fn int_var(name: &str, id: TermId) -> Self {
        Term::Var { name: name.to_string(), sort: Sort::Int, id }
    }

    /// Create an uninterpreted variable.
    pub fn uninterpreted_var(name: &str, sort_name: &str, id: TermId) -> Self {
        Term::Var {
            name: name.to_string(),
            sort: Sort::Uninterpreted(sort_name.to_string()),
            id,
        }
    }

    /// Create a function application.
    pub fn app(func: &str, args: Vec<TermId>, sort: Sort, id: TermId) -> Self {
        Term::App { func: func.to_string(), args, sort, id }
    }

    /// Get the term's unique identifier, if it has one.
    pub fn id(&self) -> Option<TermId> {
        match self {
            Term::Var { id, .. } => Some(*id),
            Term::App { id, .. } => Some(*id),
            _ => None,
        }
    }

    /// Get the sort of this term.
    pub fn sort(&self) -> &Sort {
        match self {
            Term::Const(ConstValue::Bool(_)) => &Sort::Bool,
            Term::Const(ConstValue::Int(_)) => &Sort::Int,
            Term::Var { sort, .. } => sort,
            Term::App { sort, .. } => sort,
            Term::Eq(_, _) => &Sort::Bool,
            Term::Not(_) | Term::And(_, _) | Term::Or(_, _) => &Sort::Bool,
            Term::Add(_, _) | Term::Mul(_, _) => &Sort::Int,
            Term::Lt(_, _) => &Sort::Bool,
        }
    }

    /// Whether this term is Boolean-sorted.
    pub fn is_bool(&self) -> bool {
        self.sort() == &Sort::Bool
    }

    /// Whether this term is integer-sorted.
    pub fn is_int(&self) -> bool {
        self.sort() == &Sort::Int
    }

    /// Get all sub-term IDs referenced by this term.
    pub fn subterms(&self) -> Vec<TermId> {
        match self {
            Term::Const(_) | Term::Var { .. } => vec![],
            Term::App { args, .. } => args.clone(),
            Term::Eq(a, b) => vec![*a, *b],
            Term::Not(a) => vec![*a],
            Term::And(a, b) | Term::Or(a, b) => vec![*a, *b],
            Term::Add(a, b) | Term::Mul(a, b) | Term::Lt(a, b) => vec![*a, *b],
        }
    }
}

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::Const(ConstValue::Bool(b)) => write!(f, "{}", b),
            Term::Const(ConstValue::Int(n)) => write!(f, "{}", n),
            Term::Var { name, .. } => write!(f, "{}", name),
            Term::App { func, args, .. } => {
                write!(f, "{}({})", func, args.iter().map(|a| format!("t{}", a)).collect::<Vec<_>>().join(", "))
            }
            Term::Eq(a, b) => write!(f, "(t{} = t{})", a, b),
            Term::Not(a) => write!(f, "(¬t{})", a),
            Term::And(a, b) => write!(f, "(t{} ∧ t{})", a, b),
            Term::Or(a, b) => write!(f, "(t{} ∨ t{})", a, b),
            Term::Add(a, b) => write!(f, "(t{} + t{})", a, b),
            Term::Mul(a, b) => write!(f, "(t{} × t{})", a, b),
            Term::Lt(a, b) => write!(f, "(t{} < t{})", a, b),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bool_var() {
        let t = Term::bool_var("x", 0);
        assert!(t.is_bool());
        assert_eq!(t.id(), Some(0));
    }

    #[test]
    fn test_int_var() {
        let t = Term::int_var("y", 1);
        assert!(t.is_int());
        assert_eq!(t.id(), Some(1));
    }

    #[test]
    fn test_uninterpreted_var() {
        let t = Term::uninterpreted_var("z", "S", 2);
        assert!(matches!(t.sort(), Sort::Uninterpreted(s) if s == "S"));
    }

    #[test]
    fn test_const_values() {
        let b = Term::Const(ConstValue::Bool(true));
        assert!(b.is_bool());
        let n = Term::Const(ConstValue::Int(42));
        assert!(n.is_int());
    }

    #[test]
    fn test_function_application() {
        let f = Term::app("f", vec![0, 1], Sort::Int, 2);
        assert_eq!(f.subterms(), vec![0, 1]);
        assert_eq!(f.id(), Some(2));
    }

    #[test]
    fn test_equality_term() {
        let eq = Term::Eq(0, 1);
        assert!(eq.is_bool());
        assert_eq!(eq.subterms(), vec![0, 1]);
    }

    #[test]
    fn test_display_format() {
        let v = Term::bool_var("x", 0);
        assert_eq!(format!("{}", v), "x");
        let eq = Term::Eq(0, 1);
        assert_eq!(format!("{}", eq), "(t0 = t1)");
    }

    #[test]
    fn test_sort_equality() {
        assert_eq!(Sort::Bool, Sort::Bool);
        assert_eq!(Sort::Int, Sort::Int);
        assert_ne!(Sort::Bool, Sort::Int);
    }
}
