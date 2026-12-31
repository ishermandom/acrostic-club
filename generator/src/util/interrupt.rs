use safe_once_async::detached::{JoinTransparent, spawn_transparent};
use std::future::Future;
use std::thread;
use tokio::select;
use tokio::signal::ctrl_c;
use tokio::sync::{mpsc, oneshot};

type Cleanup = Box<dyn 'static + Send + FnOnce() -> JoinTransparent<anyhow::Result<()>>>;

#[derive(Clone)]
pub struct CleanupSender(mpsc::UnboundedSender<Cleanup>);

pub struct CleanupReceiver(mpsc::UnboundedReceiver<Cleanup>);

pub fn channel() -> (CleanupSender, CleanupReceiver) {
    let (tx, rx) = mpsc::unbounded_channel();
    (CleanupSender(tx), CleanupReceiver(rx))
}

impl CleanupSender {
    pub fn send<Fu: 'static + Sync + Send + Future<Output = anyhow::Result<()>>>(&self, fu: Fu) {
        self.0.send(Box::new(|| spawn_transparent(fu))).ok();
    }
}

impl CleanupReceiver {
    pub async fn cleanup(mut self) -> anyhow::Result<()> {
        while let Some(next) = self.0.recv().await {
            next().await?;
        }
        Ok(())
    }
}

pub async fn run_with_interrupts<
    F: 'static + Send + FnOnce(CleanupSender) -> Fu,
    Fu: 'static + Send + Future<Output = anyhow::Result<()>>,
>(
    f: F,
) -> anyhow::Result<()> {
    let (tx, rx) = channel();
    let () = select!(
        result = ctrl_c() => anyhow::Result::<()>::Ok(result?),
        result = spawn_transparent(f(tx)) => anyhow::Result::<()>::Ok(result?),
    )?;
    let () = select!(
        result = ctrl_c() => anyhow::Result::<()>::Ok(result?),
        result = rx.cleanup() => anyhow::Result::<()>::Ok(result?),
    )?;
    Ok(())
}

// Runs `work`, such as a long search, without blocking other tasks, and returns its result. Ctrl-C
// abandons the work at once, since the work has a thread of its own that ends with the program.
// Under Tokio's `spawn_blocking`, the program would instead keep running until the work finished.
//
// `work` shouldn't write files, since Ctrl-C could then cut a write off partway.
pub async fn run_interruptibly<T: 'static + Send>(work: impl 'static + Send + FnOnce() -> T) -> T {
    let (sender, receiver) = oneshot::channel();
    thread::spawn(move || {
        // Sending fails only when the caller has stopped waiting, such as after Ctrl-C, so nothing
        // needs the result.
        sender.send(work()).ok();
    });
    receiver
        .await
        .expect("the work should finish without panicking")
}
