//! The time each step of packing and unpacking takes in prototype 1, for
//! `bench proto pack --timings` and `bench proto unpack --timings`: how much of it is spent in
//! the own code (split, codes, store, base64, check) and how much in zstd. Pure: the clock is
//! passed in, as a function that gives the time since a fixed start; a timer without one times
//! nothing, so packing without `--timings` reads no clock.
//!
//! A step is timed by laps: [`Timer::lap`] counts the time since the lap before for its step.
//! Steps that interleave value by value (split, codes, store) take a lap per value, so the
//! timer also counts how often it read the clock and estimates what that cost.

use std::time::Duration;

use serde::Serialize;

/// A step of packing or unpacking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Reading the input and the dictionary.
    Read,
    /// Packing: the tar members joined to one text, every line split into skeleton and values
    /// and filled again to check it comes back, the values put into the streams of their paths.
    Split,
    /// UUIDs and timestamps to their codes when packing, back from them when unpacking; when
    /// packing, every value that is no long string is tried.
    Codes,
    /// Long strings found again by their BLAKE3 and replaced by a reference when packing; every
    /// entry hashed with BLAKE3 into the lookup of the store when unpacking.
    Store,
    /// BLAKE3 over the whole text when packing; over the unpacked file when unpacking.
    Checksum,
    /// The store written as its streams, base64 found and decoded, when packing; read back
    /// and base64 encoded again when unpacking.
    Base64,
    /// The index built and every frame compressed with zstd.
    Compress,
    /// The packed bytes unpacked again in memory and compared with the input.
    Check,
    /// Every frame decompressed.
    Decompress,
    /// The index read, every skeleton filled with its values (those without a code taken from
    /// the store or as written), the files cut out and the tar put together again.
    Join,
    /// Writing the output, and when packing the bytes per kind of stream.
    Write,
}

/// The steps of packing, in the order of the JSON.
pub const PACK: [Step; 9] = [
    Step::Read,
    Step::Split,
    Step::Codes,
    Step::Store,
    Step::Checksum,
    Step::Base64,
    Step::Compress,
    Step::Check,
    Step::Write,
];

/// The steps of unpacking, in the order of the JSON.
pub const UNPACK: [Step; 8] = [
    Step::Read,
    Step::Decompress,
    Step::Base64,
    Step::Store,
    Step::Join,
    Step::Codes,
    Step::Checksum,
    Step::Write,
];

/// How often [`Timer::on`] reads the clock to estimate what one read costs.
const CALIBRATION: u32 = 1000;

impl Step {
    /// The name of the step in the JSON.
    fn name(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Split => "split",
            Self::Codes => "codes",
            Self::Store => "store",
            Self::Checksum => "checksum",
            Self::Base64 => "base64",
            Self::Compress => "compress",
            Self::Check => "check",
            Self::Decompress => "decompress",
            Self::Join => "join",
            Self::Write => "write",
        }
    }
}

/// A clock: the time since a fixed start.
pub type Clock<'a> = &'a dyn Fn() -> Duration;

/// The time spent per step.
type Spent = [Duration; 11];

/// Adds up the time of each step from laps on a clock.
pub struct Timer<'a> {
    clock: Option<Clock<'a>>,
    /// The time of the last lap.
    last: Duration,
    spent: Spent,
    /// How often a lap read the clock.
    reads: u32,
    /// What one read of the clock costs, estimated when the timer started.
    per_read: Duration,
}

impl<'a> Timer<'a> {
    /// A timer that times nothing and never reads a clock.
    pub fn off() -> Self {
        Self {
            clock: None,
            last: Duration::ZERO,
            spent: Spent::default(),
            reads: 0,
            per_read: Duration::ZERO,
        }
    }

    /// A timer on `clock` that starts now, after reading the clock [`CALIBRATION`] times to
    /// estimate what one read costs.
    pub fn on(clock: Clock<'a>) -> Self {
        let first = clock();
        let mut last = first;
        for _ in 0..CALIBRATION {
            last = clock();
        }
        let calibration = last.saturating_sub(first);
        Self {
            clock: Some(clock),
            last,
            spent: Spent::default(),
            reads: 0,
            per_read: calibration.checked_div(CALIBRATION).unwrap_or_default(),
        }
    }

    /// Counts the time since the last lap, or since the start, for `step`.
    pub fn lap(&mut self, step: Step) {
        if let Some(clock) = self.clock {
            let now = clock();
            let slot = slot(&mut self.spent, step);
            *slot = slot.saturating_add(now.saturating_sub(self.last));
            self.last = now;
            self.reads = self.reads.saturating_add(1);
        }
    }

    /// The time of each of `steps`, its share of their sum, and the reads of the clock.
    pub fn timings(&self, steps: &[Step]) -> Timings {
        let mut spent = self.spent;
        let times: Vec<(Step, Duration)> = steps
            .iter()
            .map(|&step| (step, *slot(&mut spent, step)))
            .collect();
        let total = times
            .iter()
            .fold(Duration::ZERO, |sum, &(_, time)| sum.saturating_add(time));
        let share = |time: Duration| {
            if total.is_zero() {
                0.0
            } else {
                time.div_duration_f64(total)
            }
        };
        Timings {
            steps: times
                .into_iter()
                .map(|(step, time)| Timed {
                    step: step.name(),
                    seconds: time.as_secs_f64(),
                    share: share(time),
                })
                .collect(),
            total_seconds: total.as_secs_f64(),
            clock_reads: self.reads,
            clock_seconds: self.per_read.saturating_mul(self.reads).as_secs_f64(),
        }
    }
}

/// The time spent in `step`.
fn slot(spent: &mut Spent, step: Step) -> &mut Duration {
    let [
        read,
        split,
        codes,
        store,
        checksum,
        base64,
        compress,
        check,
        decompress,
        join,
        write,
    ] = spent;
    match step {
        Step::Read => read,
        Step::Split => split,
        Step::Codes => codes,
        Step::Store => store,
        Step::Checksum => checksum,
        Step::Base64 => base64,
        Step::Compress => compress,
        Step::Check => check,
        Step::Decompress => decompress,
        Step::Join => join,
        Step::Write => write,
    }
}

/// What `--timings` writes: numbers only.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Timings {
    /// Every step in its order, also those that took no time.
    pub steps: Vec<Timed>,
    /// The time of every step together.
    pub total_seconds: f64,
    /// How often the steps read the clock.
    pub clock_reads: u32,
    /// An estimate of the time those reads took, spread over the steps they timed.
    pub clock_seconds: f64,
}

/// The time of one step.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Timed {
    pub step: &'static str,
    pub seconds: f64,
    /// The share of the total, from 0 to 1; 0 when the total is 0.
    pub share: f64,
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// A clock that moves on by one second at every read.
    fn ticking(ticks: &Cell<u64>) -> impl Fn() -> Duration + '_ {
        || {
            ticks.set(ticks.get().saturating_add(1));
            Duration::from_secs(ticks.get())
        }
    }

    #[test]
    fn laps_count_for_their_step_and_shares_add_up() {
        let ticks = Cell::new(0);
        let clock = ticking(&ticks);
        let mut timer = Timer::on(&clock);
        assert_eq!(ticks.get(), u64::from(CALIBRATION) + 1);
        for step in [
            Step::Read,
            Step::Split,
            Step::Split,
            Step::Codes,
            Step::Write,
        ] {
            timer.lap(step);
        }
        let timings = timer.timings(&PACK);
        let shown: Vec<(&str, f64, f64)> = timings
            .steps
            .iter()
            .map(|timed| (timed.step, timed.seconds, timed.share))
            .collect();
        assert_eq!(
            shown,
            [
                ("read", 1.0, 0.2),
                ("split", 2.0, 0.4),
                ("codes", 1.0, 0.2),
                ("store", 0.0, 0.0),
                ("checksum", 0.0, 0.0),
                ("base64", 0.0, 0.0),
                ("compress", 0.0, 0.0),
                ("check", 0.0, 0.0),
                ("write", 1.0, 0.2),
            ]
        );
        assert_eq!(
            (
                timings.total_seconds,
                timings.clock_reads,
                timings.clock_seconds
            ),
            (5.0, 5, 5.0)
        );
    }

    #[test]
    fn every_step_has_its_own_name_and_slot() {
        let ticks = Cell::new(0);
        let clock = ticking(&ticks);
        let mut timer = Timer::on(&clock);
        let every = [PACK.as_slice(), UNPACK.as_slice()].concat();
        for (laps, &step) in (1..).zip(&every) {
            for _ in 0..laps {
                timer.lap(step);
            }
        }
        let timings = timer.timings(&every);
        let names: Vec<&str> = timings.steps.iter().map(|timed| timed.step).collect();
        assert_eq!(
            names,
            [
                "read",
                "split",
                "codes",
                "store",
                "checksum",
                "base64",
                "compress",
                "check",
                "write",
                "read",
                "decompress",
                "base64",
                "store",
                "join",
                "codes",
                "checksum",
                "write",
            ]
        );
        let unpacking = timer.timings(&UNPACK);
        let seconds: Vec<f64> = unpacking.steps.iter().map(|timed| timed.seconds).collect();
        assert_eq!(seconds, [11.0, 11.0, 18.0, 17.0, 14.0, 18.0, 21.0, 26.0]);
    }

    #[test]
    fn a_timer_that_is_off_reads_no_clock() {
        let mut timer = Timer::off();
        timer.lap(Step::Split);
        let timings = timer.timings(&UNPACK);
        assert!(timings.steps.iter().all(|timed| timed.seconds == 0.0));
        assert!(timings.steps.iter().all(|timed| timed.share == 0.0));
        assert_eq!(
            serde_json::to_string(&timings).unwrap(),
            format!(
                "{{\"steps\":[{}],\"total_seconds\":0.0,\"clock_reads\":0,\"clock_seconds\":0.0}}",
                UNPACK
                    .map(|step| format!(
                        "{{\"step\":\"{}\",\"seconds\":0.0,\"share\":0.0}}",
                        step.name()
                    ))
                    .join(",")
            )
        );
    }
}
