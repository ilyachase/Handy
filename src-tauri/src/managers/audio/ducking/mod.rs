use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        mpsc, Arc,
    },
    thread,
    time::{Duration, Instant},
};

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows::Output;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos::Output;
#[cfg(any(target_os = "linux", test))]
mod linux;
#[cfg(target_os = "linux")]
use linux::Output;

type Callback = Box<dyn FnOnce() + Send>;
enum Command {
    Start(u8, Arc<AtomicU64>, u64),
    Restore(Option<Callback>),
    Shutdown(mpsc::Sender<()>),
}

// Keep the endpoint and all volume changes on one thread. In particular a
// new capture must never snapshot the middle of the previous restore ramp.
#[derive(Clone)]
pub(super) struct Controller(mpsc::Sender<Command>);

impl Controller {
    pub fn new() -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("output-volume".into())
            .spawn(move || {
                run(rx, Output::open, Duration::from_millis(150));
            })?;
        Ok(Self(tx))
    }

    pub fn start(&self, amount: u8, current: Arc<AtomicU64>, generation: u64) {
        if amount > 0 {
            let _ = self.0.send(Command::Start(amount, current, generation));
        }
    }

    pub fn restore(&self, callback: Option<Callback>) {
        let _ = self.0.send(Command::Restore(callback));
    }

    pub fn shutdown(&self) {
        let (tx, rx) = mpsc::channel();
        if self.0.send(Command::Shutdown(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(2));
        }
    }
}

trait Volume {
    fn level(&self) -> Option<f32>;
    fn set(&self, level: f32) -> bool;
}

struct Active<V> {
    output: V,
    original: f32,
    applied: f32,
}

impl<V: Volume> Active<V> {
    fn ramp(&mut self, target: f32, duration: Duration, current: impl Fn() -> bool) {
        let start = Instant::now();
        let from = self.applied;
        for i in 1..=10 {
            thread::sleep((duration * i / 10).saturating_sub(start.elapsed()));
            if !current() {
                break;
            }
            let level = if i == 10 {
                target
            } else {
                from + (target - from) * i as f32 / 10.0
            };
            if !self.output.set(level) {
                log::warn!("Failed to set output volume");
                break;
            }
            self.applied = level;
        }
    }

    fn restore(mut self, duration: Duration) {
        if self.applied == self.original {
            return;
        }
        // Leave manual adjustments made during dictation alone.
        if self
            .output
            .level()
            .is_some_and(|v| (v - self.applied).abs() > 0.0001)
        {
            return;
        }
        self.ramp(self.original, duration, || true);
        if self.applied != self.original && !self.output.set(self.original) {
            log::warn!("Failed to restore output volume");
        }
    }
}

fn run<V: Volume>(rx: mpsc::Receiver<Command>, open: impl Fn() -> Option<V>, duration: Duration) {
    let mut active: Option<Active<V>> = None;
    for command in rx {
        match command {
            Command::Start(amount, current, generation) => {
                let valid = || current.load(Ordering::Acquire) == generation;
                if !valid() || amount == 0 || active.is_some() {
                    continue;
                }
                let Some(output) = open() else { continue };
                let Some(original) = output.level().filter(|v| v.is_finite() && *v > 0.0) else {
                    continue;
                };
                let mut session = Active {
                    output,
                    original,
                    applied: original,
                };
                session.ramp(
                    original * f32::from(100 - amount.min(100)) / 100.0,
                    duration,
                    valid,
                );
                // Devices can quantize levels, so remember the actual value.
                session.applied = session.output.level().unwrap_or(session.applied);
                active = Some(session);
            }
            Command::Restore(callback) => {
                if let Some(session) = active.take() {
                    session.restore(duration);
                }
                if let Some(callback) = callback {
                    callback();
                }
            }
            Command::Shutdown(done) => {
                if let Some(session) = active.take() {
                    session.restore(duration);
                }
                let _ = done.send(());
                return;
            }
        }
    }
    if let Some(session) = active {
        session.restore(duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    struct Fake<'a>(&'a RefCell<Vec<f32>>);
    impl Volume for Fake<'_> {
        fn level(&self) -> Option<f32> {
            self.0.borrow().last().copied()
        }
        fn set(&self, x: f32) -> bool {
            self.0.borrow_mut().push(x);
            true
        }
    }
    fn simulate(amount: u8, generation: u64, initial: f32) -> Vec<f32> {
        let levels = RefCell::new(vec![initial]);
        let (tx, rx) = mpsc::channel();
        tx.send(Command::Start(
            amount,
            Arc::new(AtomicU64::new(1)),
            generation,
        ))
        .unwrap();
        tx.send(Command::Restore(None)).unwrap();
        drop(tx);
        run(rx, || Some(Fake(&levels)), Duration::ZERO);
        levels.into_inner()
    }
    #[test]
    fn relative_ramps_restore_exactly() {
        for (amount, target) in [(50, 0.4), (80, 0.16), (100, 0.0)] {
            let v = simulate(amount, 1, 0.8);
            assert!((v[10] - target).abs() < 0.00001);
            assert!(v[..=10].windows(2).all(|p| p[0] >= p[1]));
            assert!(v[10..].windows(2).all(|p| p[0] <= p[1]));
            assert_eq!(v[20], 0.8);
        }
    }
    #[test]
    fn disabled_silent_or_stale_never_write() {
        assert_eq!(simulate(0, 1, 0.9), [0.9]);
        assert_eq!(simulate(80, 1, 0.0), [0.0]);
        assert_eq!(simulate(100, 0, 0.9), [0.9]);
    }
    #[test]
    fn cancellation_interrupts_ramp_and_restores() {
        let levels = RefCell::new(vec![0.9]);
        let mut active = Active {
            output: Fake(&levels),
            original: 0.9,
            applied: 0.9,
        };
        active.ramp(0.0, Duration::ZERO, || levels.borrow().len() <= 3);
        assert_eq!(levels.borrow().len(), 4);
        active.restore(Duration::ZERO);
        assert_eq!(levels.borrow().last(), Some(&0.9));
    }

    #[test]
    fn shutdown_restores_and_acknowledges_exit() {
        let levels = RefCell::new(vec![0.6]);
        let (tx, rx) = mpsc::channel();
        let (done, ack) = mpsc::channel();
        tx.send(Command::Start(100, Arc::new(AtomicU64::new(2)), 2))
            .unwrap();
        tx.send(Command::Shutdown(done)).unwrap();
        drop(tx);
        run(rx, || Some(Fake(&levels)), Duration::ZERO);
        ack.try_recv().unwrap();
        assert_eq!(levels.borrow()[10], 0.0);
        assert_eq!(levels.borrow().last(), Some(&0.6));
    }

    #[test]
    fn manual_change_survives_stop() {
        let levels = RefCell::new(vec![0.3]);
        Active {
            output: Fake(&levels),
            original: 0.9,
            applied: 0.0,
        }
        .restore(Duration::ZERO);
        assert_eq!(levels.into_inner(), [0.3]);
    }
}
