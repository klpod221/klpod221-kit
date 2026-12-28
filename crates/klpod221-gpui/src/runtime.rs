// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: MIT

use gpui::Context;
use std::future::Future;
use std::sync::Arc;
use tokio::runtime::{Builder, Handle, Runtime};
use tokio::task::JoinHandle;

/// Shared multi-threaded Tokio runtime bridge for running async domain services
/// without blocking the GPUI UI thread.
#[derive(Clone)]
pub struct TokioRuntime {
    runtime: Arc<Runtime>,
}

impl TokioRuntime {
    /// Creates a new multi-threaded Tokio runtime with all drivers enabled.
    ///
    /// # Errors
    /// Returns an `std::io::Error` if the underlying Tokio runtime fails to initialize.
    pub fn new(thread_name: &str, max_blocking_threads: usize) -> std::io::Result<Self> {
        let workers = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 4))
            .unwrap_or(4);
        let runtime = Builder::new_multi_thread()
            .worker_threads(workers)
            .max_blocking_threads(max_blocking_threads.max(1))
            .enable_all()
            .thread_name(thread_name)
            .build()?;
        Ok(Self {
            runtime: Arc::new(runtime),
        })
    }

    /// Returns a clone of the underlying Tokio runtime handle.
    pub fn handle(&self) -> Handle {
        self.runtime.handle().clone()
    }

    /// Spawns a future onto the Tokio runtime.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.runtime.spawn(future)
    }

    /// Spawns a future onto the Tokio runtime and delivers its result back onto the GPUI UI thread
    /// to update the entity `V` safely.
    pub fn spawn_to_gpui<V, T, Fut, Cb>(
        &self,
        cx: &mut Context<V>,
        future: Fut,
        on_complete: Cb,
    ) where
        V: 'static,
        T: Send + 'static,
        Fut: Future<Output = T> + Send + 'static,
        Cb: FnOnce(&mut V, T, &mut Context<V>) + 'static,
    {
        let (tx, rx) = async_channel::bounded(1);
        self.runtime.spawn(async move {
            let result = future.await;
            let _ = tx.send(result).await;
        });
        cx.spawn(async move |this, cx| {
            let Ok(result) = rx.recv().await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                on_complete(this, result, cx);
            });
        })
        .detach();
    }

    /// Blocks the current thread until the provided future completes on the Tokio runtime.
    /// Should only be called during bootstrap/shutdown outside the active GPUI event loop.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }
}
