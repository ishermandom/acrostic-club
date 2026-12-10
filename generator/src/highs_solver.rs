// Settings and readings shared by the answer search's HiGHS solves: choosing answers and placing
// their letters.

use std::num::NonZeroU32;

use highs::{HighsModelStatus, HighsSolutionStatus, Model, SolvedModel};

// Quiets the solver and fixes its path, so that a puzzle gets the same answers on every run, under
// any load: with one thread and a fixed seed, one build of the solver takes the same steps on every
// run of the same model.
pub fn make_deterministic(model: &mut Model) {
    model.make_quiet();
    model.set_threads(NonZeroU32::new(1).expect("one should be nonzero"));
    model.set_option("parallel", "off");
    model.set_option("random_seed", 0);
}

// Whether the solve found a solution, proven optimal or merely feasible.
//
// The solution status is read raw rather than through the `highs` crate's `primal_solution_status`,
// which panics whenever HiGHS skips solving. HiGHS skips any model with no columns, such as the
// model for a puzzle that no lexicon word suits, and then reports no status at all. The crate fills
// that gap with -1, a value its own accessor rejects.
pub fn has_solution(solved: &SolvedModel) -> bool {
    let solution_status = solved.int_info_value(c"primal_solution_status");
    solved.status() == HighsModelStatus::Optimal
        || matches!(solution_status, Ok(status) if status == HighsSolutionStatus::Feasible as i64)
}

// The whole number that a solved integer column holds. HiGHS works in floating point and counts a
// column as whole once it lies within a millionth of a whole number, so it may report a chosen
// yes-or-no column as 0.9999999 or an unchosen one as 0.0000003. Rounding recovers the 1 and the 0.
pub fn whole_number(value: f64) -> usize {
    value.round() as usize
}
