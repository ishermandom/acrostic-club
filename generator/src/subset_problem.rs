// A choice of some items from a list, posed as an `IntegerProgram`. Each item is either chosen or
// not, and each requirement bounds a count or a sum over the chosen items. Any choice that meets
// every requirement serves equally well, so the solver keeps the first it finds.

use std::collections::BTreeMap;

use itertools::Itertools;

use crate::integer_program::Bound::{AtMost, Between};
use crate::integer_program::{Bound, IntegerProgram, SolveLimits, SolveOutcome, Variable};

// A choice of some of a list of items, built up one requirement at a time.
pub struct SubsetProblem<Item> {
    program: IntegerProgram,
    // Each item, paired with the variable that says whether it is chosen.
    items: Vec<(Item, Variable)>,
}

impl<Item> SubsetProblem<Item> {
    // A problem that may choose any of `items`, with no requirements yet.
    pub fn new(items: impl IntoIterator<Item = Item>) -> Self {
        let mut program = IntegerProgram::new();
        // Each item's variable is a whole number from 0 to 1: a yes-or-no choice.
        let yes_or_no = Between(0, 1);
        // Each variable's cost, its weight in the total that the solver minimizes, is zero, so that
        // no choice is preferred over another.
        let cost = 0.0;
        let items = items
            .into_iter()
            .map(|item| (item, program.add_variable(yes_or_no, cost)))
            .collect();
        Self { program, items }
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
        // An item that adds nothing stays out of the sum, which keeps the program small.
        let terms = self.items.iter().filter_map(|(item, variable)| {
            let added = amount(item);
            (added > 0).then_some((*variable, i32::from(added)))
        });
        self.program.require_weighted_sum(bound, terms);
    }

    // Requires each group to hold at most one chosen item, where `groups_of` gives the groups that
    // an item belongs to. For example, grouping answers by their roots keeps any two chosen answers
    // from sharing a root.
    pub fn require_at_most_one_per_group<Group: Ord, Groups: IntoIterator<Item = Group>>(
        &mut self,
        groups_of: impl Fn(&Item) -> Groups,
    ) {
        let mut variables_by_group: BTreeMap<Group, Vec<Variable>> = BTreeMap::new();
        for (item, variable) in &self.items {
            for group in groups_of(item) {
                variables_by_group.entry(group).or_default().push(*variable);
            }
        }
        // A group of one item can't hold two, so skipping it keeps the program small.
        for variables in variables_by_group
            .into_values()
            .filter(|variables| variables.len() >= 2)
        {
            let terms = variables.into_iter().map(|variable| (variable, 1));
            self.program.require_weighted_sum(AtMost(1), terms);
        }
    }

    // Chooses items that meet every requirement, within `limits`. Finds the chosen items' indices
    // in the list of items. Fails when the solve runs past the time limit.
    pub fn solve_within(&self, limits: SolveLimits) -> anyhow::Result<SolveOutcome<Vec<usize>>> {
        Ok(match self.program.solve_within(limits)? {
            SolveOutcome::Found(solution) => {
                let is_chosen = |(_, variable): &(Item, Variable)| solution.value(*variable) == 1;
                SolveOutcome::Found(self.items.iter().positions(is_chosen).collect())
            }
            SolveOutcome::NoneExist => SolveOutcome::NoneExist,
            SolveOutcome::SearchRanOut => SolveOutcome::SearchRanOut,
        })
    }
}
