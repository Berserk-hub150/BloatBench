# BloatBench

Rank local workloads by elapsed time and sampled process peak memory.

**0.1.0 · Experimental · MIT**

## Build and try

Use stable Rust 1.85+ and Windows x64. JSON analysis also runs on Linux. Try the included synthetic data first.

```powershell
cargo test --locked
cargo build --locked --release
.\target\release\bloatbench.exe report v1.json v2.json
.\target\release\bloatbench.exe measure rustc current version-check 5 rustc.exe --version
```

Use measure APP VERSION TASK ODD_COUNT EXECUTABLE [ARGS...]. It executes a trusted program 1–31 times and waits for each exit. Use finite, non-destructive tasks only. Save stdout as UTF-8 JSON without a BOM. For example in PowerShell 7 add `| Set-Content -Encoding utf8 run.local.json`. Use a full executable path for size measurements.

Report takes multiple app files. The rankings are local, with independent lists for elapsed time and available memory peaks. There is no hosted leaderboard.

Times measure process lifetime including launch and polling, not UI readiness. Peak working set is sampled for the direct child only every ~5 ms. Missing measurements are null. Short tasks and multi-process apps are poor comparisons. Use the same host, OS, inputs and cache conditions.
