// Tests for `run_interruptibly`, which runs long work that Ctrl-C may abandon.

use std::sync::mpsc;
use std::time::Duration;

use acrostic_generator::util::interrupt::run_interruptibly;
use tokio::runtime::Runtime;

#[tokio::test]
async fn finished_work_returns_its_result() {
    assert_eq!(run_interruptibly(|| 6 * 7).await, 42);
}

#[tokio::test]
#[should_panic(expected = "the work should finish without panicking")]
async fn a_panic_in_the_work_makes_the_caller_panic() {
    run_interruptibly(|| panic!("the work went wrong")).await
}

// Ctrl-C shuts down the runtime, which would wait for the work if `spawn_blocking` ran it.
#[test]
fn shutting_down_the_runtime_leaves_unfinished_work_behind() {
    let (start_sender, start_receiver) = mpsc::channel();
    let (finish_sender, finish_receiver) = mpsc::channel::<()>();
    let runtime = Runtime::new().expect("a Tokio runtime should start");
    runtime.spawn(run_interruptibly(move || {
        start_sender
            .send(())
            .expect("the test should wait for the work to start");
        // Works until the test says to finish, or gives up so that a failing test still ends.
        finish_receiver.recv_timeout(Duration::from_secs(10)).ok();
    }));
    start_receiver.recv().expect("the work should start");

    drop(runtime);

    // The work holds the receiver until it finishes, so a successful send means that it's still
    // running.
    finish_sender
        .send(())
        .expect("the work should still be running after the shutdown");
}
