# Benchmarks

The programs in this folder compare Globw with Python, C++, Go and Java on the same
algorithms, measuring three things: **speed**, **peak memory** and **lines of code**.
This file records *what* is measured, *how*, and *on which machine*, so the numbers
have context and can be reproduced.

## The machine

Every number in this file was measured on one desktop on 2026-12-03:

| Component | Detail |
|-----------|--------|
| **CPU**   | AMD Ryzen 7 9800X3D: 8 cores / 16 threads, 4.7 GHz base, 8 MB L2, 96 MB L3 (3D V-Cache) |
| **RAM**   | 32 GB DDR5 (2 modules, 4800 MT/s) |
| **GPU**   | AMD Radeon RX 9070 XT (used only when the GPU backend is enabled; not in these tests) |
| **OS**    | Windows 11 Pro 10.0.26200, power plan "High performance" |
| **Globw** | 0.1.8-dev (commit `3cde3ee`), `cargo build --release` with rustc 1.99.0; JIT on Cranelift 0.138 |
| **C++**   | MSVC 19.44 (Visual Studio 2022), `/O2` |
| **Go**    | go 1.27.4 (`go build`, default settings) |
| **Java**  | Java 21.0.11 LTS (HotSpot), started with the JDK's own `java.exe` |
| **Python**| CPython 3.14.10 (its JIT on with `PYTHON_JIT=1` where stated), NumPy 2.5.4 |

Times are **machine-dependent**: they scale with the CPU, memory bandwidth and
toolchain versions above. Re-run on your own hardware for numbers you can trust; the
commands are below.

## Method

- **Speed**: the **median** of 5 runs (9 in the Go comparison, 3 for Python at full
  power), after one warm-up run that is not counted. Each run is a fresh process, so
  start-up is included for every language alike. The `±` next to a time is the spread
  between the fastest and the slowest run: a large one means a noisy result.
- **Peak memory**: the most RAM the process held at once (its peak working set), as
  Windows records it for the finished process. Java is started with the JDK's
  `java.exe` directly: the `java` on the PATH is a launcher that runs the JVM in a
  second process, whose memory it would not show.
- **Lines of code**: the lines of each program after putting it in its language's
  standard layout (`gofmt` for Go, `clang-format` for C++ and Java, PEP 8's one
  statement a line for Python), blank lines and comments not counted. The C++, Go
  and Java programs read the problem size from the command line, which costs them
  one or two lines.
- **Results checked**: every program prints its result, and the runner compares it
  with Globw's; a table is only kept when all agree.
- **Fair pairs**: one core against one core (*base vs base*), or every core against
  every core (*max vs max*, Go parallelised by hand with goroutines). Mixing the two
  is said explicitly where it happens.
- Small tests last 50-100 ms, of which ~45-60 ms are the operating system starting a
  process (the same for every language here); the larger tests are for comparing
  compiled speed.

To reproduce: `cargo build --release` in the repository, then in `bench/`:
`cpp\build.bat`, `go\build.bat`, `javac -d java java\*.java`, `python full.py`; for
the large Go comparison `large\build.bat` then `python large\run.py`; for Python at
full power `python pymax\run.py`. `python full.py --lines` counts the lines only.

## The programs

| Test     | What it does | Size |
|----------|--------------|------|
| `fibb`   | naive recursive Fibonacci | `fib(35)` |
| `sumb`   | a tight counting loop | 200,000,000 iterations |
| `mandel` | Mandelbrot escape-time, float math in nested loops | 900×600, 200 iterations |
| `sieve`  | sieve of Eratosthenes, then the count of primes | up to 10,000,000 |
| `ew`     | element-wise `sqrt(a·a + b·b)`, then the sum | 20,000,000 elements, 10 times |
| `trans`  | element-wise `exp(a·1e-7) + log(a) + sin(a)`, then the sum | 20,000,000 elements, 10 times |
| `reduce` | sum, norm and mean | 50,000,000 elements, 20 times |
| `matmul` | dense matrix multiply, then the sum | 1200 × 1200, 10 times |

The first four are plain code; the last four are arrays (`nungw` in Globw, NumPy in
Python, plain loops on one core in C++, Go and Java).

## Every language: speed, memory, lines

`python full.py`. Globw runs twice: as the interpreter alone, and with its JIT, as
`import jit` turns it on. Java runs twice too: normally, with its JIT, and with
`-Xint`, its bytecode interpreter alone, which is the like-for-like comparison with
Globw's interpreter (plain code only).

### Speed (median of 5)

| Test | Globw | Globw JIT | Python / NumPy | C++ | Go | Java | Java `-Xint` |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 0.57 s ±9% | 89 ms ±7% | 0.77 s ±3% | 99 ms ±30% | 81 ms ±3% | 0.12 s ±17% | 0.39 s ±7% |
| Sum loop, 200 million steps | 1.23 s ±2% | 80 ms ±22% \* | 3.89 s ±3% | 0.15 s ±19% | 0.15 s ±21% | 0.21 s ±7% | 1.15 s ±3% |
| Mandelbrot, 900 x 600 | 0.94 s ±5% | 66 ms ±18% \* | 1.96 s ±4% | 99 ms ±29% | 98 ms ±25% | 0.14 s ±11% | 0.59 s ±6% |
| Sieve up to 10 million | 0.54 s ±9% | 83 ms ±17% \* | 0.81 s ±10% | 83 ms ±33% | 94 ms ±34% | 0.12 s ±22% | 0.34 s ±10% |
| sqrt(a*a + b*b), 20 M values x 10 | 0.30 s ±18% | 0.30 s ±5% | 1.10 s ±4% | 0.36 s ±12% | 0.50 s ±5% | 0.54 s ±7% | n/a |
| exp, log and sin, 20 M values x 10 | 0.53 s ±6% | 0.52 s ±4% | 2.77 s ±4% | 1.86 s ±1% | 3.09 s ±1% | 4.75 s ±1% | n/a |
| Sum, norm and mean, 50 M values x 20 | 0.46 s ±3% | 0.46 s ±2% | 1.36 s ±2% | 0.90 s ±3% | 0.92 s ±5% | 0.96 s ±3% | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 0.16 s ±12% | 0.16 s ±12% | 0.23 s ±13% | 3.91 s ±2% | 3.95 s ±6% | 5.48 s ±3% | n/a |

\* the JIT runs these loops on every core by itself; the C++, Go and Java versions
are plain loops on one core. For a fair comparison with Go see the next section. On
arrays `nungw` uses every core and SIMD against C++, Go and Java loops on one core: a
BLAS library and threads would speed those up, the matrix multiply most of all.

### Peak memory

| Test | Globw | Globw JIT | Python / NumPy | C++ | Go | Java | Java `-Xint` |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 16 MB | 18 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Sum loop, 200 million steps | 16 MB | 19 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Mandelbrot, 900 x 600 | 16 MB | 19 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Sieve up to 10 million | 25 MB | 29 MB | 99 MB | 14 MB | 26 MB | 55 MB | 50 MB |
| sqrt(a*a + b*b), 20 M values x 10 | 656 MB | 656 MB | 994 MB | 492 MB | 497 MB | 543 MB | n/a |
| exp, log and sin, 20 M values x 10 | 496 MB | 496 MB | 834 MB | 332 MB | 337 MB | 368 MB | n/a |
| Sum, norm and mean, 50 M values x 20 | 416 MB | 416 MB | 434 MB | 412 MB | 417 MB | 448 MB | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 64 MB | 65 MB | 106 MB | 47 MB | 51 MB | 79 MB | n/a |

### Lines of code

| Test | Globw | Python / NumPy | C++ | Go | Java |
|---|---:|---:|---:|---:|---:|
| Recursive fib(35) | 10 | 7 | 9 | 9 | 8 |
| Sum loop, 200 million steps | 7 | 6 | 8 | 9 | 8 |
| Mandelbrot, 900 x 600 | 24 | 18 | 20 | 22 | 24 |
| Sieve up to 10 million | 24 | 17 | 16 | 23 | 15 |
| sqrt(a*a + b*b), 20 M values x 10 | 14 | 9 | 20 | 26 | 18 |
| exp, log and sin, 20 M values x 10 | 14 | 8 | 20 | 24 | 18 |
| Sum, norm and mean, 50 M values x 20 | 12 | 7 | 20 | 25 | 18 |
| Matrix multiply, 1200 x 1200 x 10 | 14 | 9 | 22 | 34 | 23 |

### What the tables say

- **Speed.** With its JIT, Globw is level with C++ and Go on plain code, and ahead of
  everything on arrays. Its interpreter alone is 1.4-3.2× faster than CPython but
  behind Java's bytecode interpreter (`-Xint`) on all four plain tests, by 7% on the
  counting loop up to 1.6× on the sieve and the float loop: the place to improve.
- **Memory.** On plain code Globw sits between C++ and Python. On arrays it uses
  30-50% more than C++ and Go on the element-wise tests (656 MB against 492 MB):
  it keeps one temporary array more than they do. Python with NumPy uses the most.
- **Lines.** Python is the shortest everywhere. Globw takes 1-7 lines more than
  Python, for its `variables:` declarations (the price of types checked before the
  program runs), and fewer than C++, Go and Java on arrays.

## Globw with its JIT against Go, fairly

The plain-code tests made ten times bigger, so the computation decides
(`large/`, `python large/run.py`, median of 9 interleaved runs, results checked):

| Test | base: Globw | base: Go | max: Globw | max: Go (goroutines) |
|---|---:|---:|---:|---:|
| Sum loop, 2 billion steps | 1.031 s | 1.017 s | 0.185 s | 0.203 s |
| Mandelbrot, 2700 x 1800 | 0.524 s | 0.463 s | 0.099 s | 0.095 s |
| Fill and count two 10 M arrays x 100 | 1.602 s | 1.228 s | 0.325 s | 0.266 s |

*base*: one core each (Globw with `GLOBW_JIT_NO_PAR=1`). *max*: every core, Globw as
`import jit` runs it, Go parallelised by hand with goroutines, a `WaitGroup` and
partial sums. On one core Go is ahead by 1-30%; on every core Globw is 9% ahead on
the sum loop, 4% behind on Mandelbrot and 22% behind on fill-and-count. The
difference is in what one writes: the Globw programs are the plain loops, made
parallel by the JIT with exactly the sequential result and errors; the Go ones are
30-40 lines of hand-written concurrency.

## Python at full power

Globw with its JIT against CPython 3.14 with its own JIT (`PYTHON_JIT=1`) and the
standard library only, each test written in its fastest standard-library form
(`pymax/`, `python pymax/run.py`, median of 3, results checked):

| Test | Globw | Python | Globw faster |
|---|---:|---:|---:|
| Recursive fib(35) | 0.095 s | 0.75 s | 7.8x |
| Sum loop, 200 million steps | 0.072 s | 3.89 s | 54x |
| Mandelbrot, 900 x 600 | 0.076 s | 1.77 s | 23x |
| Sieve up to 10 million | 0.077 s | 0.11 s | 1.4x |
| sqrt(a*a + b*b), 20 M values x 10 | 0.30 s | 31.2 s | 104x |
| exp, log and sin, 20 M values x 10 | 0.52 s | 24.7 s | 48x |
| Sum, norm and mean, 50 M values x 20 | 0.48 s | 23.5 s | 49x |
| Matrix multiply, 1200 x 1200 x 10 | 0.18 s | 145 s | 785x |

Python's sieve uses two operations written in C (a `bytearray` slice assignment and
`.count`), and its start-up is a large part of its time.

## Other runners

`bench.py` (Globw against Python only, one run each) and `run.ps1` (a PowerShell
subset) are kept for a quick check; `cpp/compare.py` and `java/compare.py` compare
one language at a time. `full.py` replaces `all.py`, which measured speed only, as
the best of three.

## Caveats

These are honest, reproducible comparisons, not a marketing lab. A run on one machine
wobbles by a few percent (the `±` columns show how much); a shared CI runner would
wobble more, which is why there is no automated benchmark job. The point is the ratio
(*Globw against the alternative on the same box*), not an absolute score.
