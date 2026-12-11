// A choice of some items from a list, posed as an integer program for the HiGHS solver. Each item
// is either chosen or not, and each requirement bounds a count or a sum over the chosen items. Any
// choice that meets every requirement serves equally well, so the solver keeps the first it finds.
//
// HiGHS sees the problem as a grid, with a column for each item and a row for each requirement. A
// column holds a variable that the solver sets to 1 when it chooses the item and to 0 when it
// doesn't. A row's entries say how much each chosen item adds to the requirement's total, and the
// row's bounds say where that total must land. For the source AB, the quote letters
// `"AB LU MT OT NE DR"`, and three candidate answers, the answer search poses this grid:
//
// ```text
//                   ALMOND  BUTTER  BOTTLE   total must be
// starts with A        1       0       0     exactly 1
// starts with B        0       1       1     exactly 1
// copies of T          0       2       2     exactly 2
// copies of L          1       0       1     exactly 1
// ```
//
// Choosing ALMOND and BUTTER gives the totals 1, 1, 2, and 1, which meets every requirement.
// Choosing BOTTLE in place of BUTTER makes two L's, one more than the quote holds.

use std::ops::Bound::{Included, Unbounded};

use highs::{Col, ColProblem, RowProblem};

// Where a requirement's total must land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Exactly(usize),
    AtLeast(usize),
    AtMost(usize),
    // From the first number to the second, both included.
    Between(usize, usize),
}

// A choice of some of a list of items, built up one requirement at a time.
pub struct SubsetProblem<Item> {
    problem: RowProblem,
    // Each item, paired with the variable that says whether it is chosen.
    items: Vec<(Item, Col)>,
}

impl<Item> SubsetProblem<Item> {
    // A problem that may choose any of `items`, with no requirements yet.
    pub fn new(items: impl IntoIterator<Item = Item>) -> Self {
        let mut problem = RowProblem::new();
        // Each item's variable is a whole number from 0 to 1: a yes-or-no choice.
        let yes_or_no = 0..=1;
        // Each variable's cost, its weight in the total that the solver minimizes, is zero, so that
        // no choice is preferred over another.
        let cost = 0.0;
        let items = items
            .into_iter()
            .map(|item| (item, problem.add_integer_column(cost, yes_or_no.clone())))
            .collect();
        Self { problem, items }
    }

    // Requires the number of chosen items for which `is_counted` holds to land within `bound`. For
    // example, `Exactly(2)` with a test for answers that start with A chooses exactly two answers
    // that start with A.
    pub fn require_count(&mut self, bound: Bound, is_counted: impl Fn(&Item) -> bool) {
        self.require_sum(bound, |item| u8::from(is_counted(item)));
    }

    // Requires the chosen items' total `amount` to land within `bound`. For example, `Exactly(2)`
    // with each answer's count of T's chooses answers that hold two T's among them.
    pub fn require_sum(&mut self, bound: Bound, amount: impl Fn(&Item) -> u8) {
        // An item that adds nothing stays out of the row. Sparse rows keep the problem small.
        let entries = self.items.iter().filter_map(|(item, column)| {
            let added = amount(item);
            (added > 0).then_some((*column, f64::from(added)))
        });
        // The lowest and highest totals allowed, either of which may be open.
        let (lowest, highest) = match bound {
            Bound::Exactly(total) => (Included(total), Included(total)),
            Bound::AtLeast(total) => (Included(total), Unbounded),
            Bound::AtMost(total) => (Unbounded, Included(total)),
            Bound::Between(low, high) => (Included(low), Included(high)),
        };
        let as_float = |total: usize| total as f64;
        self.problem
            .add_row((lowest.map(as_float), highest.map(as_float)), entries);
    }

    // The finished problem, laid out by column, as HiGHS takes it. Column `i` of a solution says
    // whether the solver chose item `i`.
    pub fn into_highs_problem(self) -> ColProblem {
        self.problem.into()
    }
}
