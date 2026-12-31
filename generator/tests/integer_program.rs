// Tests for `IntegerProgram`: whole-number variables with costs, under requirements on their sums.
#![cfg(feature = "highs")]

use acrostic_generator::integer_program::Bound::{AtLeast, AtMost, Between, Exactly};
use acrostic_generator::integer_program::{Bound, IntegerProgram};

#[test]
fn the_solver_settles_on_the_lowest_total_cost() {
    let mut program = IntegerProgram::new();
    let cheap = program.add_variable(Between(0, 3), 1.0);
    let dear = program.add_variable(Between(0, 3), 2.0);
    program.require_sum(Exactly(3), [cheap, dear]);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!((solution.value(cheap), solution.value(dear)), (3, 0));
}

#[test]
fn a_variable_stays_within_its_bound() {
    // The costs pull `low` as low as it can go, and `high` as high.
    let mut program = IntegerProgram::new();
    let low = program.add_variable(Between(2, 5), 1.0);
    let high = program.add_variable(Between(2, 5), -1.0);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!((solution.value(low), solution.value(high)), (2, 5));
}

#[test]
fn a_negative_amount_subtracts_from_the_sum() {
    // `total` less `other` is at most 1, so `other` is at least 3, and its cost keeps it there.
    let mut program = IntegerProgram::new();
    let total = program.add_variable(Exactly(4), 0.0);
    let other = program.add_variable(AtLeast(0), 1.0);
    program.require_weighted_sum(AtMost(1), [(total, 1), (other, -1)]);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!(solution.value(other), 3);
}

#[test]
fn an_excess_is_how_far_a_sum_goes_past_its_limit() {
    let mut program = IntegerProgram::new();
    let total = program.add_variable(Exactly(4), 0.0);
    let excess = program.penalize_excess([total], 1, 1.0);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!(solution.value(excess), 3);
}

#[test]
fn an_excess_is_zero_when_a_sum_stays_within_its_limit() {
    let mut program = IntegerProgram::new();
    let total = program.add_variable(Exactly(1), 0.0);
    let excess = program.penalize_excess([total], 1, 1.0);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!(solution.value(excess), 0);
}

#[test]
fn a_program_whose_requirements_no_values_meet_has_no_solution() {
    let mut program = IntegerProgram::new();
    let variable = program.add_variable(Between(0, 3), 0.0);
    program.require_sum(AtLeast(5), [variable]);

    let solution = program.solve().expect("the solve should finish");

    assert!(solution.is_none());
}

// --- bounds ---

#[test]
fn a_bound_allows_the_values_that_land_within_it() {
    let allowed = |bound: Bound| -> Vec<usize> { (0..6).filter(|&n| bound.allows(n)).collect() };

    assert_eq!(allowed(Exactly(2)), [2]);
    assert_eq!(allowed(AtLeast(4)), [4, 5]);
    assert_eq!(allowed(AtMost(1)), [0, 1]);
    assert_eq!(allowed(Between(2, 4)), [2, 3, 4]);
}

#[test]
fn a_bound_knows_its_upper_limit() {
    assert_eq!(Exactly(2).highest(), Some(2));
    assert_eq!(AtLeast(4).highest(), None);
    assert_eq!(AtMost(1).highest(), Some(1));
    assert_eq!(Between(2, 4).highest(), Some(4));
}
