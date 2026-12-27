use serde_json::{json, Value as V};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn load(path: &str) -> Result<V> {
    let bytes = std::fs::read(path)?;
    Ok(serde_json::from_slice(
        bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes),
    )?)
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    println!("{}", serde_json::to_string_pretty(&run(&args)?)?);
    Ok(())
}
#[cfg(windows)]
fn memory(child: &std::process::Child) -> Option<u64> {
    use std::os::windows::io::AsRawHandle;
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        size: u32,
        faults: u32,
        peak: usize,
        current: usize,
        other: [usize; 6],
    }
    #[link(name = "psapi")]
    extern "system" {
        fn GetProcessMemoryInfo(
            handle: *mut std::ffi::c_void,
            counters: *mut Counters,
            size: u32,
        ) -> i32;
    }
    let mut c = Counters::default();
    c.size = std::mem::size_of::<Counters>() as u32;
    // The Child owns the live handle and the writable buffer has the Win32 structure size.
    let ok = unsafe { GetProcessMemoryInfo(child.as_raw_handle(), &mut c, c.size) };
    (ok != 0).then_some(c.peak as u64 / 1024)
}
#[cfg(not(windows))]
fn memory(child: &std::process::Child) -> Option<u64> {
    let status = std::fs::read_to_string(format!("/proc/{}/status", child.id())).ok()?;
    status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}
fn median(mut xs: Vec<u64>) -> Option<u64> {
    if xs.is_empty() {
        return None;
    }
    xs.sort_unstable();
    Some(xs[xs.len() / 2])
}
fn measure(args: &[String]) -> Result<V> {
    use std::{
        process::{Command, Stdio},
        time::{Duration, Instant},
    };
    let [app, version, workload, count, exe, extra @ ..] = args else {
        return Err("measure APP VERSION TASK REPEATS EXE [ARG...]".into());
    };
    let n = count.parse::<usize>()?;
    if !(1..=31).contains(&n) || n % 2 == 0 {
        return Err("Use an odd count from 1 to 31".into());
    }
    let mut times = vec![];
    let mut ram = vec![];
    for _ in 0..n {
        let start = Instant::now();
        let mut child = Command::new(exe)
            .args(extra)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()?;
        let mut peak = None;
        loop {
            peak = peak.max(memory(&child));
            if let Some(status) = child.try_wait()? {
                if !status.success() {
                    return Err("workload failed".into());
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        times.push(start.elapsed().as_micros() as u64);
        if let Some(k) = peak {
            ram.push(k)
        }
    }
    Ok(
        json!({"app":app,"version":version,"task":workload,"system":std::env::consts::OS,"runs_us":times,"median_us":median(times.clone()),"peak_kib":median(ram),"binary_bytes":std::fs::metadata(exe).ok().map(|m|m.len())}),
    )
}
fn run(a: &[String]) -> Result<V> {
    if a[0] == "measure" {
        return measure(&a[1..]);
    }
    if a[0] != "report" || a.len() < 3 {
        return Err("report FILE FILE ...".into());
    }
    let rows = a[1..].iter().map(|p| load(p)).collect::<Result<Vec<_>>>()?;
    for r in &rows {
        if r["system"] != rows[0]["system"]
            || r["task"] != rows[0]["task"]
            || !r["task"].is_string()
            || !r["median_us"].is_u64()
        {
            return Err("Expected same OS and task with valid timings".into());
        }
    }
    analyze(rows)
}
#[test]
fn midpoint() {
    assert_eq!(median(vec![9, 1, 7]), Some(7));
    assert_eq!(median(vec![]), None)
}
fn analyze(mut rows: Vec<V>) -> Result<V> {
    let mut slow = rows.clone();
    slow.sort_by_key(|r| std::cmp::Reverse(r["median_us"].as_u64()));
    rows.retain(|r| r["peak_kib"].is_u64());
    rows.sort_by_key(|r| std::cmp::Reverse(r["peak_kib"].as_u64()));
    Ok(json!({"slowest_first":slow,"largest_peak_first":rows}))
}
