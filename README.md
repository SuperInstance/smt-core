# smt-core

An SMT (Satisfiability Modulo Theories) solver core with theory combination and congruence closure.

## Features

- **Term representation**: Variables, constants, function applications, equality, arithmetic
- **Congruence closure**: Efficient union-find based equality reasoning with uninterpreted functions
- **Theory solvers**: Equality theory and difference arithmetic with union-find and negative cycle detection
- **Theory combination**: Nelson-Oppen style combination with equality propagation
- **Model generation**: Construct satisfying assignments from equivalence classes

## Installation

```toml
[dependencies]
smt-core = "0.1.0"
```

## Usage

```rust
use smt_core::{Term, CongruenceClosure, Model};

let mut cc = CongruenceClosure::new();
let a = cc.make_term("a");
let b = cc.make_term("b");
cc.merge(a, b);
assert!(cc.are_congruent(a, b));

let model = Model::from_congruence_closure(&cc);
assert_eq!(model.get_uninterpreted(a), model.get_uninterpreted(b));
```

## Architecture

| Module | Description |
|--------|-------------|
| `term` | Term representation with sorts and sub-terms |
| `theory` | Theory solver trait, equality theory, and arithmetic theory |
| `congruence` | Congruence closure with union-find and function congruence |
| `combination` | Nelson-Oppen theory combination |
| `model` | Model construction and evaluation |

## License

MIT OR Apache-2.0
