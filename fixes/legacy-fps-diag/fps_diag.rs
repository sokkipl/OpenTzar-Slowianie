use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

const PERIOD: Duration = Duration::from_secs(3);
static ENABLED: OnceLock<bool> = OnceLock::new();
static SAMPLES: Mutex<Samples> = Mutex::new(Samples([Stat::ZERO; 4]));

pub fn enabled() -> bool {
    *ENABLED.get_or_init(|| matches!(std::env::var("OT_FPS_DIAG").as_deref(), Ok("1")))
}

#[derive(Clone, Copy)]
pub enum Stage {
    Simulation = 1,
    Fog = 2,
    Minimap = 3,
}

#[derive(Clone, Copy)]
struct Stat {
    n: u64,
    sum: Duration,
    max: Duration,
}

impl Stat {
    const ZERO: Self = Self { n: 0, sum: Duration::ZERO, max: Duration::ZERO };

    fn add(&mut self, elapsed: Duration) {
        self.n += 1;
        self.sum += elapsed;
        self.max = self.max.max(elapsed);
    }
}

struct Samples([Stat; 4]);

pub struct Span(Option<(Stage, Instant)>);

pub fn span(stage: Stage) -> Span {
    Span(enabled().then(|| (stage, Instant::now())))
}

impl Drop for Span {
    fn drop(&mut self) {
        if let Some((stage, start)) = self.0 {
            let elapsed = start.elapsed();
            if let Ok(mut samples) = SAMPLES.lock() {
                samples.0[stage as usize].add(elapsed);
            }
        }
    }
}

#[derive(Default)]
pub struct FrameWindow {
    map: Option<(u32, usize)>,
}

impl FrameWindow {
    /// One elapsed real-frame delta; includes waiting and is not GPU-only time.
    pub fn record(&mut self, map: Option<(u32, usize)>, dt: Duration) {
        if !enabled() {
            return;
        }
        let line = {
            let Ok(mut data) = SAMPLES.lock() else { return };
            if self.map != map {
                self.map = map;
                data.0 = [Stat::ZERO; 4];
                return;
            }
            let Some((generation, side)) = map else { return };
            if dt.is_zero() {
                return;
            }
            data.0[0].add(dt);
            if data.0[0].sum < PERIOD {
                return;
            }
            let stats = std::mem::replace(&mut data.0, [Stat::ZERO; 4]);
            format_stats(generation, side, stats)
        };
        // Open only once per summary; no per-frame writes, no PII in these lines.
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open("FPS_TEST3.log") {
            let _ = writeln!(file, "{line}");
        }
    }
}

fn format_stats(generation: u32, side: usize, stats: [Stat; 4]) -> String {
    let frame = stats[0];
    let fps = if frame.sum.is_zero() { 0.0 } else { frame.n as f64 / frame.sum.as_secs_f64() };
    let mut line = format!("map={generation} side={side} frames={} fps={fps:.2}", frame.n);
    for (name, s) in ["frame", "simulation", "fog", "minimap"].into_iter().zip(stats) {
        let total = s.sum.as_secs_f64() * 1000.0;
        let avg = if s.n == 0 { 0.0 } else { total / s.n as f64 };
        let max = s.max.as_secs_f64() * 1000.0;
        use std::fmt::Write as _;
        let _ = write!(line, " {name}_n={} {name}_total_ms={total:.2} {name}_avg_ms={avg:.2} {name}_max_ms={max:.2}", s.n);
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_distinguishes_average_call_and_frame_frequency() {
        let mut stats = [Stat::ZERO; 4];
        stats[0].add(Duration::from_millis(500));
        stats[0].add(Duration::from_millis(500));
        stats[2].add(Duration::from_millis(100));
        let s = format_stats(1, 256, stats);
        assert!(s.contains("side=256 frames=2 fps=2.00"));
        assert!(s.contains("fog_n=1 fog_total_ms=100.00 fog_avg_ms=100.00"));
        assert!(s.contains("minimap_n=0 minimap_total_ms=0.00"));
    }
}
