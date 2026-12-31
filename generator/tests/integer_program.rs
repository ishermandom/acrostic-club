// Tests for `IntegerProgram`: whole-number variables, under requirements on their sums.
#![cfg(feature = "highs")]

use acrostic_generator::integer_program::Bound::{AtLeast, AtMost, Between, Exactly};
use acrostic_generator::integer_program::{Bound, IntegerProgram};

#[test]
fn the_solver_finds_values_that_meet_every_requirement() {
    // The two add up to 5 and the second is at least 3, so the first is at most 2. The last
    // requirement leaves only 2.
    let mut program = IntegerProgram::new();
    let first = program.add_variable(Between(0, 5));
    let second = program.add_variable(Between(0, 5));
    program.require_sum(Exactly(5), [first, second]);
    program.require_sum(AtLeast(3), [second]);
    program.require_sum(AtLeast(2), [first]);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!((solution.value(first), solution.value(second)), (2, 3));
}

#[test]
fn a_variable_stays_within_its_bound() {
    // Each sum is within reach only when both variables take the lowest value that their bound
    // allows, or both take the highest.
    for (sum_bound, expected) in [(AtMost(4), 2), (AtLeast(10), 5)] {
        let mut program = IntegerProgram::new();
        let first = program.add_variable(Between(2, 5));
        let second = program.add_variable(Between(2, 5));
        program.require_sum(sum_bound, [first, second]);

        let solution = program
            .solve()
            .expect("the solve should finish")
            .expect("the program should have a solution");

        assert_eq!(solution.value(first), expected);
        assert_eq!(solution.value(second), expected);
    }
}

#[test]
fn a_negative_amount_subtracts_from_the_sum() {
    // `total` less `other` is at most 1, so `other` is at least 3, the most that it may be.
    let mut program = IntegerProgram::new();
    let total = program.add_variable(Exactly(4));
    let other = program.add_variable(AtMost(3));
    program.require_weighted_sum(AtMost(1), [(total, 1), (other, -1)]);

    let solution = program
        .solve()
        .expect("the solve should finish")
        .expect("the program should have a solution");

    assert_eq!(solution.value(other), 3);
}

#[test]
fn a_program_whose_requirements_no_values_meet_has_no_solution() {
    let mut program = IntegerProgram::new();
    let variable = program.add_variable(Between(0, 3));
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
