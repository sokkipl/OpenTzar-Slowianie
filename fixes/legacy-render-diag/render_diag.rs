//! Optional CPU-side boundary measurements for OpenTzar's diagnostic build only.
use std::{sync::OnceLock, time::{Duration, Instant}};

/// Render-side timing IDs; the application maps them to its local counters.
#[derive(Clone, Copy)]
pub enum Stage { Schedule, RenderSystem, Graph, Acquire, Submit, Present }

static SINK: OnceLock<fn(Stage, Duration)> = OnceLock::new();

/// Install the opt-in application sink. No probes acquire a timer until it is set.
pub fn install(sink: fn(Stage, Duration)) {
    let _ = SINK.set(sink);
}

pub(crate) struct Span(Option<(fn(Stage, Duration), Stage, Instant)>);

pub(crate) fn span(stage: Stage) -> Span {
    Span(SINK.get().map(|&sink| (sink, stage, Instant::now())))
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some((sink, stage, start)) = self.0 {
            sink(stage, start.elapsed());
        }
    }
}

/// Measure the CPU wall time of an existing call without inserting GPU waits.
pub(crate) fn measure<T>(stage: Stage, run: impl FnOnce() -> T) -> T {
    let _span = span(stage);
    run()
}
