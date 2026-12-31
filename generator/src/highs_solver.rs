// Solves an `IntegerProgram` with HiGHS. Only this module uses the solver itself, so it's the only
// one left out when the `highs` feature is off.

use std::num::NonZeroU32;
use std::ops::Bound::{self as RangeBound, Included, Unbounded};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;

use anyhow::bail;
use highs::{
    Col, ColProblem, HighsModelStatus, HighsSolutionStatus, Model, RowProblem, Sense, SolvedModel,
};

use crate::integer_program::{
    Bound, IntegerProgram, Requirement, Solution, SolveLimits, SolveOutcome, Variable,
};

// Solves `program`, giving up at `limits` if there are any.
pub fn run_solver(
    program: &IntegerProgram,
    limits: Option<SolveLimits>,
) -> anyhow::Result<SolveOutcome<Solution>> {
    let problem = lay_out(program);
    match limits {
        Some(limits) => solve_within(problem, limits),
        None => read_outcome(&build_model(problem).solve()),
    }
}

// Solves `problem` on a thread of its own, and fails when the solve runs past the time limit. The
// clock runs outside HiGHS, since HiGHS's own `time_limit` goes unchecked in some loops, such as
// the presolve loop that hangs HiGHS 1.16.0. HiGHS can't be interrupted from outside either, so a
// stuck solve's thread keeps a core busy while the rest of the run goes on, and ends when the
// process exits at the end of the run.
fn solve_within(
    problem: ColProblem,
    limits: SolveLimits,
) -> anyhow::Result<SolveOutcome<Solution>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut model = build_model(problem);
        model.set_option("mip_max_nodes", limits.node_limit);
        let solved = model.solve();
        // The receiver is gone only when it gave up on this solve as stuck, so there's no one to
        // tell.
        sender.send(read_outcome(&solved)).ok();
    });
    match receiver.recv_timeout(limits.time_limit) {
        Ok(outcome) => outcome,
        Err(RecvTimeoutError::Timeout) => {
            bail!("the solve is stuck: it ran past {:?}", limits.time_limit)
        }
        // The thread reports its outcome before ending unless it panics, and the panic has already
        // printed its message.
        Err(RecvTimeoutError::Disconnected) => {
            panic!("the solve's thread should report its outcome before ending")
        }
    }
}

// Lays `program` out as HiGHS takes it: a grid with a column for each variable and a row for each
// requirement.
fn lay_out(program: &IntegerProgram) -> ColProblem {
    let mut problem = RowProblem::default();
    // HiGHS minimizes the variables' total cost, but any values that meet the requirements serve
    // equally well, so every variable costs nothing.
    let cost = 0.0;
    let columns: Vec<Col> = program
        .variables
        .iter()
        .map(|&bound| problem.add_integer_column(cost, as_range(bound)))
        .collect();
    for Requirement { bound, terms } in &program.requirements {
        let entries = terms
            .iter()
            .map(|&(Variable(index), amount)| (columns[index], f64::from(amount)));
        problem.add_row(as_range(*bound), entries);
    }
    problem.into()
}

// The lowest and highest numbers that `bound` allows, in floating point as HiGHS takes them, either
// of which may be open.
fn as_range(bound: Bound) -> (RangeBound<f64>, RangeBound<f64>) {
    let (lowest, highest) = match bound {
        Bound::Exactly(value) => (Included(value), Included(value)),
        Bound::AtLeast(value) => (Included(value), Unbounded),
        Bound::AtMost(value) => (Unbounded, Included(value)),
        Bound::Between(low, high) => (Included(low), Included(high)),
    };
    let as_float = |value: usize| value as f64;
    (lowest.map(as_float), highest.map(as_float))
}

// A model that solves `problem`.
//
// The settings quiet the solver and make it deterministic, so that a puzzle gets the same answers
// on every run, under any load: with one thread and a fixed seed, one build of the solver takes the
// same steps on every run of the same model.
fn build_model(problem: ColProblem) -> Model {
    let mut model = problem.optimise(Sense::Minimise);
    model.make_quiet();
    model.set_threads(NonZeroU32::new(1).expect("one should be nonzero"));
    model.set_option("parallel", "off");
    model.set_option("random_seed", 0);
    model
}

// Reads what a finished solve found.
fn read_outcome(solved: &SolvedModel) -> anyhow::Result<SolveOutcome<Solution>> {
    if has_solution(solved) {
        let values = solved
            .get_solution()
            .columns()
            .iter()
            .map(|&value| whole_number(value))
            .collect();
        return Ok(SolveOutcome::Found(Solution { values }));
    }
    match solved.status() {
        // HiGHS reports a model without columns as empty, such as the one for a puzzle that no
        // entry suits. With no variables to add up, its requirements go unmet.
        HighsModelStatus::Infeasible | HighsModelStatus::ModelEmpty => Ok(SolveOutcome::NoneExist),
        // HiGHS reports its node limit as a solution limit; no solve here sets any other limit of
        // that kind.
        HighsModelStatus::ReachedSolutionLimit => Ok(SolveOutcome::SearchRanOut),
        status => bail!("the solver stopped without a solution, reporting {status:?}"),
    }
}

// Whether the solve found a solution, proven optimal or merely feasible.
//
// The solution status is read raw rather than through the `highs` crate's `primal_solution_status`,
// which panics whenever HiGHS skips solving. HiGHS skips any model with no columns, such as the
// model for a puzzle that no lexicon word suits, and then reports no status at all. The crate fills
// that gap with -1, a value its own accessor rejects.
fn has_solution(solved: &SolvedModel) -> bool {
    let solution_status = solved.int_info_value(c"primal_solution_status");
    solved.status() == HighsModelStatus::Optimal
        || matches!(solution_status, Ok(status) if status == HighsSolutionStatus::Feasible as i64)
}

// The whole number that a solved integer column holds. HiGHS works in floating point and counts a
// column as whole once it lies within a millionth of a whole number, so it may report a chosen
// yes-or-no column as 0.9999999 or an unchosen one as 0.0000003. Rounding recovers the 1 and the 0.
fn whole_number(value: f64) -> usize {
    value.round() as usize
}
