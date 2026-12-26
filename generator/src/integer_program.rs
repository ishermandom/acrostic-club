// An integer program: whole-number variables, each with the values it may take and a cost, and
// requirements that bound sums of the variables. A solver finds values that meet every requirement
// at the lowest total cost, where each variable adds its cost times its value.
//
// Any code can pose a program, but solving one takes the HiGHS solver, which comes only with the
// `highs` feature (see `highs_solver.rs`). Without the feature, every solve fails.
//
// A program can be seen as a grid, with a column for each variable and a row for each requirement.
// A row's entries say how much each variable's value adds to the requirement's sum, and the row's
// bounds say where that sum must land. For example, the answer search gives each candidate answer a
// yes-or-no variable, and for the source AB, the quote letters `"AB LU MT OT NE DR"`, and three
// candidates, it poses this grid:
//
// ```text
//                   ALMOND  BUTTER  BOTTLE   sum must be
// starts with A        1       0       0     exactly 1
// starts with B        0       1       1     exactly 1
// copies of T          0       2       2     exactly 2
// copies of L          1       0       1     exactly 1
// ```
//
// Choosing ALMOND and BUTTER gives the sums 1, 1, 2, and 1, which meets every requirement. Choosing
// BOTTLE in place of BUTTER makes two L's, one more than the quote holds. Every cost in the answer
// search is zero, so any choice that meets the requirements serves equally well.

use std::time::Duration;

use anyhow::bail;

#[cfg(feature = "highs")]
use crate::highs_solver::run_solver;

// Where a value must land: a variable's value, or the sum that a requirement bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Exactly(usize),
    AtLeast(usize),
    AtMost(usize),
    // From the first number to the second, both included.
    Between(usize, usize),
}

impl Bound {
    // Whether `value` lands within the bound.
    pub fn allows(self, value: usize) -> bool {
        match self {
            Bound::Exactly(exact) => value == exact,
            Bound::AtLeast(low) => value >= low,
            Bound::AtMost(high) => value <= high,
            Bound::Between(low, high) => (low..=high).contains(&value),
        }
    }

    // The highest value that the bound allows, or `None` when it sets no upper limit.
    pub fn highest(self) -> Option<usize> {
        match self {
            Bound::Exactly(value) => Some(value),
            Bound::AtLeast(_) => None,
            Bound::AtMost(high) | Bound::Between(_, high) => Some(high),
        }
    }
}

// A whole-number variable of an `IntegerProgram`: its index in the program's `variables`.
#[derive(Clone, Copy, Debug)]
pub struct Variable(pub usize);

// What a program says about one of its variables.
pub struct VariableSettings {
    // The values that the variable may take.
    pub bound: Bound,
    // How much each unit of the variable's value adds to the total that the solver minimizes.
    pub cost: f64,
}

// A sum of variables, each times an amount, that must land within a bound.
pub struct Requirement {
    pub bound: Bound,
    pub terms: Vec<(Variable, i32)>,
}

// An integer program, built up one variable and one requirement at a time.
#[derive(Default)]
pub struct IntegerProgram {
    pub variables: Vec<VariableSettings>,
    pub requirements: Vec<Requirement>,
}

impl IntegerProgram {
    // A program with no variables or requirements yet.
    pub fn new() -> Self {
        Self::default()
    }

    // Adds a whole-number variable whose value lands within `bound`, and which adds `cost` times
    // its value to the total that the solver minimizes.
    pub fn add_variable(&mut self, bound: Bound, cost: f64) -> Variable {
        self.variables.push(VariableSettings { bound, cost });
        Variable(self.variables.len() - 1)
    }

    // Requires the sum of `variables`' values to land within `bound`.
    pub fn require_sum(&mut self, bound: Bound, variables: impl IntoIterator<Item = Variable>) {
        let terms = variables.into_iter().map(|variable| (variable, 1));
        self.require_weighted_sum(bound, terms);
    }

    // Requires the sum of `terms`, each a variable's value times an amount, to land within `bound`.
    // For example, `AtMost(1)` with the terms `(total, 1)` and `(excess, -1)` makes `excess` at
    // least `total` minus 1.
    pub fn require_weighted_sum(
        &mut self,
        bound: Bound,
        terms: impl IntoIterator<Item = (Variable, i32)>,
    ) {
        let terms = terms.into_iter().collect();
        self.requirements.push(Requirement { bound, terms });
    }

    // Penalizes how far the sum of `variables`' values goes past `limit`: each unit of excess adds
    // `cost` to the total that the solver minimizes. Returns a variable that settles on the excess,
    // or on 0 when the sum stays within `limit`. For example, with a limit of 1, a sum of 4 makes
    // an excess of 3, which adds 3 times `cost`.
    //
    // The program only requires the variable to be at least the sum less `limit`. The penalty keeps
    // the solver from setting it any higher, so `cost` must be positive.
    pub fn penalize_excess(
        &mut self,
        variables: impl IntoIterator<Item = Variable>,
        limit: usize,
        cost: f64,
    ) -> Variable {
        assert!(
            cost > 0.0,
            "an excess needs a positive cost to settle on the excess, not {cost}"
        );
        let excess = self.add_variable(Bound::AtLeast(0), cost);
        let terms = variables.into_iter().map(|variable| (variable, 1));
        self.require_weighted_sum(Bound::AtMost(limit), terms.chain([(excess, -1)]));
        excess
    }

    // Solves the program for the values with the lowest total cost, or fails when no values meet
    // every requirement.
    pub fn solve(&self) -> anyhow::Result<Solution> {
        match run_solver(self, None)? {
            SolveOutcome::Found(solution) => Ok(solution),
            SolveOutcome::NoneExist => bail!("no values meet every requirement"),
            SolveOutcome::SearchRanOut => {
                unreachable!("a solve without limits should never run out")
            }
        }
    }

    // Solves the program within `limits`. Fails when the solve runs past the time limit.
    pub fn solve_within(&self, limits: SolveLimits) -> anyhow::Result<SolveOutcome<Solution>> {
        run_solver(self, Some(limits))
    }
}

// Stands in for the solver when the `highs` feature is off.
#[cfg(not(feature = "highs"))]
fn run_solver(
    _program: &IntegerProgram,
    _limits: Option<SolveLimits>,
) -> anyhow::Result<SolveOutcome<Solution>> {
    bail!("solving an integer program needs the `highs` feature")
}

// How far a solve may go before it gives up.
#[derive(Clone, Copy)]
pub struct SolveLimits {
    // How many search nodes the solve may explore. Unlike a time limit, a limit on work gives the
    // same result under any machine load.
    pub node_limit: i32,
    // How long the solve may run before it counts as stuck.
    pub time_limit: Duration,
}

// What a solve found.
pub enum SolveOutcome<Values> {
    Found(Values),
    // The solver proved that no values meet every requirement.
    NoneExist,
    // The solve explored as many nodes as its limits allow without finding anything, which proves
    // nothing about whether a solution exists.
    SearchRanOut,
}

// The values that a solve settled on.
pub struct Solution {
    // The value of each variable, in the order of the program's `variables`.
    pub values: Vec<usize>,
}

impl Solution {
    // The whole number that `variable` holds.
    pub fn value(&self, variable: Variable) -> usize {
        let Variable(index) = variable;
        self.values[index]
    }
}
