// An integer program for the HiGHS solver, built up in its own terms: whole-number variables, each
// with the values it may take and a cost, and requirements that bound sums of the variables. The
// solver finds values that meet every requirement at the lowest total cost, where each variable
// adds its cost times its value.
//
// HiGHS sees the program as a grid, with a column for each variable and a row for each requirement.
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

use std::ops;
use std::ops::Bound::{Included, Unbounded};

use anyhow::bail;
use highs::{Col, ColProblem, RowProblem, Sense};

use crate::highs_solver::{has_solution, make_deterministic, whole_number};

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
    // The lowest and highest numbers that the bound allows, in floating point as HiGHS takes them,
    // either of which may be open.
    fn as_highs_range(self) -> (ops::Bound<f64>, ops::Bound<f64>) {
        let (lowest, highest) = match self {
            Bound::Exactly(value) => (Included(value), Included(value)),
            Bound::AtLeast(value) => (Included(value), Unbounded),
            Bound::AtMost(value) => (Unbounded, Included(value)),
            Bound::Between(low, high) => (Included(low), Included(high)),
        };
        let as_float = |value: usize| value as f64;
        (lowest.map(as_float), highest.map(as_float))
    }
}

// A whole-number variable of an `IntegerProgram`.
#[derive(Clone, Copy, Debug)]
pub struct Variable(Col);

// An integer program, built up one variable and one requirement at a time.
#[derive(Default)]
pub struct IntegerProgram {
    problem: RowProblem,
}

impl IntegerProgram {
    // A program with no variables or requirements yet.
    pub fn new() -> Self {
        Self::default()
    }

    // Adds a whole-number variable whose value lands within `bound`, and which adds `cost` times
    // its value to the total that the solver minimizes.
    pub fn add_variable(&mut self, bound: Bound, cost: f64) -> Variable {
        Variable(
            self.problem
                .add_integer_column(cost, bound.as_highs_range()),
        )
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
        let entries = terms
            .into_iter()
            .map(|(Variable(column), amount)| (column, f64::from(amount)));
        self.problem.add_row(bound.as_highs_range(), entries);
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
    pub fn solve(self) -> anyhow::Result<Solution> {
        let mut model = self.into_highs_problem().optimise(Sense::Minimise);
        make_deterministic(&mut model);
        let solved = model.solve();
        if !has_solution(&solved) {
            bail!(
                "no values meet every requirement, the solver reports {:?}",
                solved.status()
            );
        }
        let values = solved.get_solution().columns().to_vec();
        Ok(Solution { values })
    }

    // The finished program, laid out by column, as HiGHS takes it. Column `i` of a solution holds
    // the value of the `i`th variable added.
    pub fn into_highs_problem(self) -> ColProblem {
        self.problem.into()
    }
}

// The values that `IntegerProgram::solve` settled on.
pub struct Solution {
    // The value of each variable, in the order the variables were added.
    values: Vec<f64>,
}

impl Solution {
    // The whole number that `variable` holds.
    pub fn value(&self, variable: Variable) -> usize {
        let Variable(column) = variable;
        whole_number(self.values[column.index()])
    }
}
