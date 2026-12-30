// Tests for `SubsetProblem`: choosing some items from a list to meet bounded counts and sums.
#![cfg(feature = "highs")]

use std::time::Duration;

use acrostic_generator::integer_program::Bound::{AtLeast, AtMost, Between, Exactly};
use acrostic_generator::integer_program::{SolveLimits, SolveOutcome};
use acrostic_generator::subset_problem::SubsetProblem;

// The items that the solver chooses from `items` under the requirements that `add_requirements`
// adds, or `None` when no choice meets them all.
fn choose_items<Item: Copy>(
    items: &[Item],
    add_requirements: impl FnOnce(&mut SubsetProblem<Item>),
) -> Option<Vec<Item>> {
    let mut problem = SubsetProblem::new(items.iter().copied());
    add_requirements(&mut problem);
    let limits = SolveLimits {
        node_limit: 1000,
        time_limit: Duration::from_secs(60),
    };
    match problem
        .solve_within(limits)
        .expect("the solve should finish")
    {
        SolveOutcome::Found(indices) => {
            Some(indices.into_iter().map(|index| items[index]).collect())
        }
        SolveOutcome::NoneExist => None,
        SolveOutcome::SearchRanOut => panic!("so small a problem should never run out"),
    }
}

#[test]
fn a_count_counts_the_chosen_items_that_pass_its_test() {
    let chosen = choose_items(&["apple", "avocado", "banana"], |problem| {
        problem.require_count(Exactly(2), |fruit| fruit.starts_with('a'));
        problem.require_count(Exactly(0), |fruit| fruit.starts_with('b'));
    });

    assert_eq!(chosen, Some(vec!["apple", "avocado"]));
}

#[test]
fn a_sum_adds_up_each_chosen_items_amount() {
    // Powers of two give each total one choice of items.
    let chosen = choose_items(&[1, 2, 4, 8], |problem| {
        problem.require_sum(Exactly(5), |amount| *amount);
    });

    assert_eq!(chosen, Some(vec![1, 4]));
}

#[test]
fn at_least_allows_a_total_above_its_bound() {
    // Choosing every item makes a total of 15.
    let chosen = choose_items(&[1, 2, 4, 8], |problem| {
        problem.require_count(Exactly(4), |_| true);
        problem.require_sum(AtLeast(14), |amount| *amount);
    });

    assert_eq!(chosen, Some(vec![1, 2, 4, 8]));
}

#[test]
fn at_most_allows_a_total_below_its_bound() {
    // Choosing no items makes a total of 0.
    let chosen = choose_items(&[1, 2, 4, 8], |problem| {
        problem.require_count(Exactly(0), |_| true);
        problem.require_sum(AtMost(3), |amount| *amount);
    });

    assert_eq!(chosen, Some(vec![]));
}

#[test]
fn between_allows_a_total_inside_its_range() {
    // Of the single items, only 4 lies from 3 to 5.
    let chosen = choose_items(&[1, 2, 4, 8], |problem| {
        problem.require_count(Exactly(1), |_| true);
        problem.require_sum(Between(3, 5), |amount| *amount);
    });

    assert_eq!(chosen, Some(vec![4]));
}

#[test]
fn requirements_that_no_choice_meets_leave_no_solution() {
    let chosen = choose_items(&[1, 2, 4, 8], |problem| {
        problem.require_count(AtLeast(5), |_| true);
    });

    assert_eq!(chosen, None);
}

#[test]
fn at_most_one_item_of_each_group_is_chosen() {
    // APPLE and AVOCADO fall in the same group, the one for their first letter.
    let chosen = choose_items(&["apple", "avocado"], |problem| {
        problem.require_count(Exactly(2), |_| true);
        problem.require_at_most_one_per_group(|fruit| fruit.chars().next());
    });

    assert_eq!(chosen, None);
}

#[test]
fn items_of_different_groups_may_all_be_chosen() {
    let chosen = choose_items(&["apple", "banana"], |problem| {
        problem.require_count(Exactly(2), |_| true);
        problem.require_at_most_one_per_group(|fruit| fruit.chars().next());
    });

    assert_eq!(chosen, Some(vec!["apple", "banana"]));
}

#[test]
fn an_item_falls_in_each_of_its_groups() {
    // Each item falls in a group for each of its letters, so BC shares B with AB and C with CD.
    let chosen = choose_items(&["ab", "bc", "cd"], |problem| {
        problem.require_count(Exactly(2), |_| true);
        problem.require_at_most_one_per_group(|letters| letters.chars());
    });

    assert_eq!(chosen, Some(vec!["ab", "cd"]));
}
