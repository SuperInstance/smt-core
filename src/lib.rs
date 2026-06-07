//! # smt-core
//!
//! An SMT (Satisfiability Modulo Theories) solver core with theory combination
//! and congruence closure.
//!
//! ## Features
//!
//! - Term representation with function symbols and variables
//! - Congruence closure for equality reasoning
//! - Theory combination framework
//! - Model generation for satisfiable formulas
//!
//! ## Example
//!
//! ```
//! use smt_core::{Term, CongruenceClosure};
//!
//! let mut cc = CongruenceClosure::new();
//! let a = cc.make_term("a");
//! let b = cc.make_term("b");
//! cc.merge(a, b);
//! assert!(cc.are_congruent(a, b));
//! ```

mod term;
mod theory;
mod congruence;
mod combination;
mod model;

pub use term::{Term, TermId, Sort};
pub use theory::{Theory, TheoryResult};
pub use congruence::CongruenceClosure;
pub use combination::{TheoryCombinator, CombinationResult};
pub use model::Model;
