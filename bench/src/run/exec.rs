//! The edge of `bench run` to the outside: the clock, the tools it starts and the machine it
//! runs on. The only module of `bench` that reads the clock; `bench proto --timings` times its
//! steps with its [`stopwatch`].

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::num::NonZero;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::render::{self, Machine};

/// Wall-clock time and peak memory of one command, or of several added up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    pub time: Duration,
    pub peak_kib: u64,
}

impl Usage {
    /// Both together: the times added, the larger peak.
    pub fn and(self, other: Self) -> Self {
        Self {
            time: self.time.saturating_add(other.time),
            peak_kib: self.peak_kib.max(other.peak_kib),
        }
    }
}

/// Runs `command` with `sh -c` under GNU time (`time -f %M -o <peak>`), with `vars` in its
/// environment, standard input and output on `/dev/null` and standard error passed through.
/// Returns the wall-clock time from start to end of GNU time, and the peak resident memory in
/// KiB that GNU time writes to the file `peak`. A command that fails is an error.
pub fn measure(command: &str, vars: &[(&str, &OsStr)], peak: &Path) -> io::Result<Usage> {
    let mut child = Command::new("time");
    child
        .args(["-f", "%M", "-o"])
        .arg(peak)
        .args(["sh", "-c", command])
        .envs(vars.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    let elapsed = stopwatch();
    let status = child
        .status()
        .map_err(|err| io::Error::new(err.kind(), format!("GNU time did not start: {err}")))?;
    let time = elapsed();
    if !status.success() {
        return Err(io::Error::other(format!("ended with {status}")));
    }
    let report = fs::read_to_string(peak)?;
    let peak_kib = report
        .trim()
        .parse()
        .map_err(|_| io::Error::other("GNU time reported no peak memory"))?;
    Ok(Usage { time, peak_kib })
}

/// A monotonic clock that starts now: each call gives the time since.
pub fn stopwatch() -> impl Fn() -> Duration {
    #[expect(
        clippy::disallowed_methods,
        reason = "bench run measures how long each tool takes, bench proto --timings each step"
    )]
    let start = Instant::now();
    move || start.elapsed()
}

/// The first line that is not empty of what `command` prints, run with `sh -c`.
pub fn version(command: &str) -> io::Result<String> {
    let out = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other(format!("ended with {}", out.status)));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let first = text.lines().map(str::trim).find(|line| !line.is_empty());
    Ok(first.unwrap_or_default().to_owned())
}

/// Today's date, `YYYY-MM-DD` in UTC.
pub fn today() -> String {
    #[expect(
        clippy::disallowed_methods,
        reason = "the date names the directory of the results"
    )]
    let now = SystemTime::now();
    let seconds = now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    render::date(seconds)
}

/// The machine: CPU model, logical cores and memory, from `/proc` where it exists.
pub fn machine() -> Machine {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    Machine {
        cpu: field(&cpuinfo, "model name").map(str::to_owned),
        logical_cores: thread::available_parallelism().map_or(1, NonZero::get),
        memory_kib: field(&meminfo, "MemTotal")
            .and_then(|value| value.trim_end_matches("kB").trim().parse().ok()),
    }
}

/// The value of the first line `<name> : <value>` in a file of `/proc`.
fn field<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        (key.trim() == name).then_some(value.trim())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_of_proc_files() {
        let cpuinfo = "processor\t: 0\nmodel name\t: Invented CPU @ 1 GHz\n\nmodel name\t: other\n";
        assert_eq!(field(cpuinfo, "model name"), Some("Invented CPU @ 1 GHz"));
        assert_eq!(field("MemTotal:  8000 kB\n", "MemTotal"), Some("8000 kB"));
        assert_eq!(field("no colon\n", "MemTotal"), None);
    }

    #[test]
    fn the_machine_has_at_least_one_core() {
        let machine = machine();
        assert!(machine.logical_cores >= 1);
        let has_proc = Path::new("/proc/meminfo").exists();
        assert!(!has_proc || machine.memory_kib.is_some_and(|kib| kib > 0));
    }

    #[test]
    fn usages_add_up() {
        let one = Usage {
            time: Duration::from_millis(5),
            peak_kib: 10,
        };
        let two = Usage {
            time: Duration::from_millis(7),
            peak_kib: 4,
        };
        assert_eq!(
            one.and(two),
            Usage {
                time: Duration::from_millis(12),
                peak_kib: 10
            }
        );
    }

    #[test]
    fn today_is_a_date() {
        let today = today();
        assert_eq!(today.len(), 10);
        assert!(today.starts_with("20"), "{today}");
    }

    #[test]
    fn versions_and_failures() {
        assert_eq!(
            version("printf '\\n  v1.2 \\nmore\\n'").expect("runs"),
            "v1.2"
        );
        assert_eq!(version("true").expect("runs"), "");
        let failed = version("exit 3").expect_err("fails");
        assert_eq!(failed.to_string(), "ended with exit status: 3");
    }
}
