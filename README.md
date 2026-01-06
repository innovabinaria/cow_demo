# cow_demo — `Cow` vs `String` (demo + benchmarks with Criterion)

This repo is a small lab to see, with real numbers, **when `std::borrow::Cow` saves you copies/allocations** and when **there isn’t much to gain** because you end up building a `String` anyway.

It includes:
- A **demo binary** that prints whether the result was `Borrowed` or `Owned`.
- A **benchmark suite** using **Criterion** to compare `Cow` vs `String` in classic scenarios.

---

## Tech / versions

- Rust: `rustc 1.90.0`
- Edition: 2021
- Crates:
  - `serde` + `serde_json` (deserialization)
  - `criterion` (benchmarks)

> If you don’t have Gnuplot installed, Criterion still works (it uses the `plotters` backend).

---

## Project structure

```
cow_demo/
  Cargo.toml
  src/
    lib.rs
    cow_api.rs        # Cow-based structs + JSON parse + strip_prefix_or_add
    string_api.rs     # equivalent version using String
    normalize.rs      # normalization with Cow vs without Cow
    bin/
      demo.rs         # demo (prints)
  benches/
    cow_vs_string.rs  # benchmarks (Criterion)
```

### `src/lib.rs` (current)
Exports the modules and re-exports a handy function:

```rust
#[path = "cow_api.rs"]
pub mod cow_api;

#[path = "string_api.rs"]
pub mod string_api;

#[path = "normalize.rs"]
pub mod normalize;

pub use crate::cow_api::strip_prefix_or_add;
```

---

## What does it measure?

The benchmarks cover 3 families of scenarios:

### 1) JSON deserialization (10k users)
- **`deserialize_users_cow_10k`**: deserializes into `UserCow<'a>` using `Cow<'a, str>` + `#[serde(borrow)]` (tries to borrow from the input).
- **`deserialize_users_string_10k`**: deserializes into structs with `String` (owned).
- **`deserialize_users_cow_then_into_owned_10k`**: deserializes with `Cow` and then converts everything to owned (`into_owned()`).

Goal: measure how much you save **if you mostly read/validate** vs how much you lose if you ultimately convert to `String` anyway.

### 2) Username normalization
- **clean**: already normalized (`"alice"`)
- **dirty**: needs changes (`" Alice "`)
- **trim_only**: trim only (`" alice "`)

Goal: `Cow` shines when **no changes are needed** or when you can return a borrowed slice.

### 3) “Sometimes borrow / sometimes build” function
`strip_prefix_or_add`:
- If the text starts with `"user:"`, it can return a borrowed slice (0 alloc).
- If it doesn’t, it must build `"user:{s}"` (allocation is unavoidable).

---

## How to run

### 1) Build
PowerShell (Windows):

```powershell
cargo build
```

### 2) Run the demo (Borrowed/Owned prints)
```powershell
cargo run --bin demo
```

### 3) Run benchmarks
All:

```powershell
cargo bench
```

Only this benchmark file:

```powershell
cargo bench --bench cow_vs_string
```

### 4) View the HTML report (Criterion)
Criterion generates:

- `target\criterion\report\index.html`

Open from PowerShell:

```powershell
Start-Process .\target\criterion\report\index.html
```

---

## Results (latest run)

> Summary using the **median** (the middle value in `time: [a b c]`).

| Benchmark | Cow (median) | No Cow / String (median) | Winner |
|---|---:|---:|---|
| deserialize_users_cow_10k vs string | **377.49 µs** | 944.14 µs | Cow ~**2.5×** faster |
| cow_then_into_owned_10k vs string | 1.0437 ms | **944.14 µs** | String ~**1.1×** faster |
| normalize_clean | **5.185 ns** | 29.269 ns | Cow ~**5.6×** faster |
| normalize_dirty | 32.062 ns | **30.992 ns** | Tie (String ~3% faster) |
| normalize_trim_only | **8.521 ns** | 30.197 ns | Cow ~**3.5×** faster |
| strip_prefix prefixed | **1.148 ns** | 25.614 ns | Cow ~**22×** faster |
| strip_prefix not prefixed | 72.826 ns | **72.108 ns** | Tie (tiny difference) |

---

## Conclusions

- **Cow wins when you can avoid allocations.**  
  This shows up clearly in:
  - `strip_prefix` when the prefix is already present (borrow and done).
  - “clean” and “trim_only” normalization (often you don’t need to build a `String`).

- **If you end up converting everything to owned anyway, Cow loses its charm.**  
  `deserialize_users_cow_then_into_owned_10k` is similar to (or worse than) `String` because you pay for the copies at the end, plus extra work (map/collect).

- **In the “dirty” case (when you must modify), Cow has little or no advantage.**  
  Both paths do real work. Expect ties or small differences.

Rule of thumb:
> Use `Cow` when most requests are “read-only” or “rarely changed”.  
> Use `String` directly when you almost always transform/persist everything.

---

## Stability notes (outliers)
Seeing outliers on Windows is normal (scheduler, antivirus, CPU frequency scaling).  
For more stable results:
- close heavy apps,
- run `cargo bench` 2–3 times,
- use a “High performance” power plan.

---

## Bench file details (current) + small improvement
Your `benches/cow_vs_string.rs` is fine. One small thing: you import `BatchSize` but don’t use it:

```rust
use criterion::{black_box, criterion_group, criterion_main, BatchSize, Criterion};
```

You can remove `BatchSize` to silence the warning:

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};
```

---
