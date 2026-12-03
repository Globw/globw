# Benchmarks

The programs in this folder compare Globw with Python, C++, Go and Java on the same
algorithms, measuring three things: **speed**, **peak memory** and **lines of code**.
This file records *what* is measured, *how*, and *on which machine*, so the numbers
have context and can be reproduced, and so their limits are plain.

## The machine

Every number in this file was measured on one desktop on 2026-12-03:

| Component | Detail |
|-----------|--------|
| **CPU**   | AMD Ryzen 7 9800X3D: 8 cores / 16 threads, 4.7 GHz base, 8 MB L2, 96 MB L3 (3D V-Cache) |
| **RAM**   | 32 GB DDR5 (2 modules, 4800 MT/s) |
| **GPU**   | AMD Radeon RX 9070 XT (used only when the GPU backend is enabled; not in these tests) |
| **OS**    | Windows 11 Pro 10.0.26200, power plan "High performance" |
| **Globw** | 0.1.8-dev (commit `7875a93`), `cargo build --release`; JIT on Cranelift 0.138 |
| **C++**   | MSVC 19.44 (Visual Studio 2022), `/O2` |
| **Go**    | go 1.27.4 (`go build`, default settings) |
| **Java**  | Java 21.0.11 LTS (HotSpot), started with the JDK's own `java.exe` |
| **Python**| CPython 3.14.10 (its JIT on with `PYTHON_JIT=1` where stated), NumPy 2.5.4 with OpenBLAS 0.3.34 |

One machine, one operating system: the times scale with the CPU, memory bandwidth and
toolchain versions above. Re-run on your own hardware for numbers you can trust.
Background programs were left running (a desktop, not a lab); the interleaved runs
below spread their effect over every language alike.

## Method

- **Two modes.** *Every core* (`python full.py`): each language as it runs by
  default; Globw's arrays and its JIT use every core by themselves, NumPy's matrix
  multiply uses OpenBLAS's threads, the C++, Go and Java programs are plain loops on
  one core. *One core* (`python full.py --single`): every process is created
  suspended, pinned to one logical CPU (`SetProcessAffinityMask`), then started; and
  every runtime is told to use one thread (`GOMAXPROCS=1`, `OPENBLAS_NUM_THREADS=1`,
  `RAYON_NUM_THREADS=1`, `GLOBW_JIT_NO_PAR=1`). The one-core tables are the like-for-like
  comparison of the languages; the every-core tables show what each one gives
  without extra work from the programmer.
- **Speed.** 15 timed runs of each program, after one warm-up run that is not
  counted. The runs are **interleaved**: each round runs every language once, in a
  new random order, so a slow moment of the machine hits all of them alike. Each cell
  is the **median**, with the **interquartile range** (the middle half of the runs) in
  brackets. Every run is a fresh process, so start-up is included.
- **Start-up apart.** A program that only prints `1` (`startup/`) is timed the same
  way in every language. *Execution* is the median of a test minus the median of that
  start-up, in the same language and mode: an estimate of the time spent on the
  work itself, which matters most for the short tests (process start-up is 50-100 ms
  here, about the length of the fastest runs).
- **Raw data.** Every run is in `results/raw-multi.csv` and `results/raw-single.csv`
  (test, language, run, seconds, peak bytes, output); `python report.py
  results/raw-multi.csv` rebuilds the tables below from them.
- **Peak memory.** The most RAM the process held at once (its peak working set), read
  with `GetProcessMemoryInfo` on the finished process's handle; the table shows the
  largest of the 15 runs. Java is started with the JDK's `java.exe` directly: the
  `java` on the PATH is a launcher that runs the JVM in a second process.
- **Lines of code.** The lines of each program after putting it in its language's
  standard layout (`gofmt` for Go, `clang-format` for C++ and Java, PEP 8's one
  statement a line for Python), blank lines and comments not counted.
- **Results checked.** Every output is compared with an expected value worked out
  without any of the benchmarked programs (`expected.py`): closed forms (the sum
  loop, `sqrt(a*a+b*b)`, the reduction, the matrix multiply), exact sums
  (`math.fsum`, 50-digit decimals), known values (F(35), the 664,579 primes up to
  ten million), plain arrays in place of hash maps. Integers must match exactly;
  reals to a relative 1e-9, since the order of a sum changes its last digits (no
  test produces NaN or infinity, and Globw stops on integer overflow). The one
  exception is Mandelbrot's count, which has no closed form: its reference is the
  plain-Python program. Every run of every program in both modes matched.
- **Same algorithm, standard tools.** Each program uses the language's standard
  library and nothing hand-tuned: `std::sort`, `slices.Sort`, `Arrays.sort`,
  `list.sort` and Globw's `sort`; `std::unordered_map`, Go maps, `HashMap`, `dict`
  and Globw's `dict`; plain triple loops for the C++, Go and Java matrix multiply
  (NumPy's column is the optimised-BLAS baseline: OpenBLAS). C++ objects are each
  one heap allocation (`make_unique`), as in the garbage-collected languages.

To reproduce: `cargo build --release` in the repository, then in `bench/`:
`cpp\build.bat`, `go\build.bat`, `startup\build.bat`, `javac -d java java\*.java`,
then `python full.py` and `python full.py --single` (about 15 minutes each);
`python full.py fibb sort` runs only those tests, `--runs 30` more runs, and
`python expected.py` works out the expected values again. Each program also runs
alone: `..\target\release\gw.exe fibb.gw` (the interpreter; `GLOBW_JIT=1` for the
JIT), `python fibb.py`, `cpp\fibb.exe`, `go\fibb.exe`, `java -cp java Fibb`
(`-Xint` for its interpreter). `python progress.py` in another terminal shows a
live progress bar of a run.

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
| `strings`| build 300,000 short strings, join, upper-case, split, measure | 10 rounds (3 M pieces) |
| `dict`   | hash-map updates and lookups, int keys then string keys | 1,000,000 + 500,000 updates |
| `sort`   | sort pseudo-random integers with the standard library | 2,000,000 |
| `alloc`  | create small objects, keep them in a list, read them, drop them | 10 rounds of 300,000 |

`fibb` to `sieve` are plain code; `ew` to `matmul` are arrays (`nungw` in Globw,
NumPy in Python, plain loops in C++, Go and Java); the last four are the everyday
work of a general-purpose language: text, maps, sorting, objects.

## Results

Globw runs twice: as the interpreter alone, and with its JIT, as `import jit` turns it on. Java runs twice too: normally, with its JIT, and with `-Xint`, its bytecode interpreter alone, which is the like-for-like comparison with Globw's interpreter (plain code only).

### One core: every language pinned to one CPU, one thread

| | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Start-up (prints 1) | 50 ms (49 ms–61 ms) | 49 ms (48 ms–53 ms) | 65 ms (64 ms–87 ms) | 48 ms (48 ms–51 ms) | 50 ms (49 ms–51 ms) | 96 ms (95 ms–98 ms) | 78 ms (77 ms–91 ms) |

#### Whole run: median (IQR)

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 0.32 s (0.32–0.33) | 82 ms (80 ms–88 ms) | 0.74 s (0.73–0.74) | 76 ms (75 ms–78 ms) | 78 ms (77 ms–79 ms) | 0.11 s (0.11–0.12) | 0.37 s (0.37–0.39) |
| Sum loop, 200 million steps | 0.85 s (0.84–0.85) | 0.15 s (0.15–0.16) | 3.80 s (3.79–3.83) | 0.15 s (0.14–0.16) | 0.14 s (0.14–0.16) | 0.21 s (0.21–0.22) | 1.12 s (1.11–1.13) |
| Mandelbrot, 900 x 600 | 0.48 s (0.48–0.48) | 0.11 s (0.10–0.11) | 1.92 s (1.91–1.94) | 97 ms (94 ms–0.11) | 96 ms (95 ms–97 ms) | 0.15 s (0.14–0.15) | 0.58 s (0.57–0.58) |
| Sieve up to 10 million | 0.25 s (0.24–0.25) | 78 ms (77 ms–80 ms) | 0.82 s (0.81–0.83) | 73 ms (72 ms–74 ms) | 68 ms (67 ms–77 ms) | 0.12 s (0.12–0.12) | 0.36 s (0.35–0.38) |
| sqrt(a*a + b*b), 20 M values x 10 | 1.56 s (1.56–1.56) | 1.56 s (1.56–1.57) | 1.07 s (1.07–1.08) | 0.33 s (0.33–0.34) | 0.48 s (0.48–0.49) | 0.52 s (0.52–0.53) | n/a |
| exp, log and sin, 20 M values x 10 | 4.17 s (4.17–4.18) | 4.17 s (4.17–4.19) | 2.69 s (2.67–2.70) | 1.82 s (1.82–1.84) | 3.01 s (3.00–3.02) | 4.67 s (4.65–4.70) | n/a |
| Sum, norm and mean, 50 M values x 20 | 0.48 s (0.48–0.48) | 0.48 s (0.47–0.48) | 1.33 s (1.32–1.34) | 0.88 s (0.87–0.89) | 0.88 s (0.88–0.89) | 0.94 s (0.94–0.95) | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 0.35 s (0.35–0.37) | 0.35 s (0.35–0.37) | 0.44 s (0.44–0.45) | 3.86 s (3.85–3.86) | 3.71 s (3.68–3.71) | 5.25 s (5.24–5.26) | n/a |
| Strings: build, join, split, 3 M pieces | 0.85 s (0.85–0.86) | 0.80 s (0.80–0.81) | 0.75 s (0.73–0.77) | 0.23 s (0.22–0.24) | 0.27 s (0.26–0.28) | 0.37 s (0.37–0.37) | 3.65 s (3.62–3.67) |
| Hash maps: 1.5 M updates, int and string keys | 0.28 s (0.28–0.28) | 0.39 s (0.39–0.40) | 0.33 s (0.32–0.34) | 93 ms (91 ms–93 ms) | 94 ms (93 ms–100 ms) | 0.26 s (0.26–0.27) | 0.87 s (0.86–0.88) |
| Sort 2 M integers | 0.27 s (0.27–0.28) | 0.24 s (0.23–0.24) | 0.97 s (0.95–0.98) | 0.17 s (0.17–0.17) | 0.19 s (0.18–0.19) | 0.29 s (0.29–0.29) | 0.82 s (0.81–0.83) |
| Objects: 3 M small objects | 0.63 s (0.62–0.64) | 0.88 s (0.87–0.89) | 0.72 s (0.72–0.73) | 0.15 s (0.15–0.16) | 0.15 s (0.15–0.16) | 0.14 s (0.14–0.15) | 0.38 s (0.38–0.39) |

#### Execution: median minus start-up

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 0.27 s | 34 ms | 0.67 s | 28 ms | 28 ms | 18 ms | 0.30 s |
| Sum loop, 200 million steps | 0.80 s | 0.10 s | 3.73 s | 97 ms | 95 ms | 0.12 s | 1.04 s |
| Mandelbrot, 900 x 600 | 0.43 s | 56 ms | 1.86 s | 49 ms | 46 ms | 49 ms | 0.50 s |
| Sieve up to 10 million | 0.20 s | 29 ms | 0.76 s | 25 ms | 18 ms | 25 ms | 0.28 s |
| sqrt(a*a + b*b), 20 M values x 10 | 1.51 s | 1.51 s | 1.01 s | 0.28 s | 0.43 s | 0.43 s | n/a |
| exp, log and sin, 20 M values x 10 | 4.12 s | 4.12 s | 2.62 s | 1.77 s | 2.96 s | 4.58 s | n/a |
| Sum, norm and mean, 50 M values x 20 | 0.43 s | 0.43 s | 1.26 s | 0.83 s | 0.83 s | 0.85 s | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 0.30 s | 0.31 s | 0.37 s | 3.81 s | 3.66 s | 5.15 s | n/a |
| Strings: build, join, split, 3 M pieces | 0.80 s | 0.75 s | 0.69 s | 0.18 s | 0.22 s | 0.27 s | 3.57 s |
| Hash maps: 1.5 M updates, int and string keys | 0.23 s | 0.34 s | 0.26 s | 45 ms | 44 ms | 0.16 s | 0.79 s |
| Sort 2 M integers | 0.22 s | 0.19 s | 0.90 s | 0.12 s | 0.14 s | 0.20 s | 0.74 s |
| Objects: 3 M small objects | 0.58 s | 0.83 s | 0.66 s | 0.10 s | 0.10 s | 43 ms | 0.30 s |

#### Peak memory

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 16 MB | 18 MB | 19 MB | 13 MB | 15 MB | 42 MB | 38 MB |
| Sum loop, 200 million steps | 16 MB | 18 MB | 19 MB | 13 MB | 15 MB | 42 MB | 38 MB |
| Mandelbrot, 900 x 600 | 16 MB | 18 MB | 19 MB | 13 MB | 15 MB | 42 MB | 38 MB |
| Sieve up to 10 million | 25 MB | 28 MB | 99 MB | 14 MB | 25 MB | 53 MB | 48 MB |
| sqrt(a*a + b*b), 20 M values x 10 | 655 MB | 655 MB | 993 MB | 492 MB | 496 MB | 525 MB | n/a |
| exp, log and sin, 20 M values x 10 | 495 MB | 495 MB | 833 MB | 332 MB | 336 MB | 364 MB | n/a |
| Sum, norm and mean, 50 M values x 20 | 415 MB | 415 MB | 433 MB | 412 MB | 416 MB | 446 MB | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 64 MB | 64 MB | 86 MB | 47 MB | 50 MB | 77 MB | n/a |
| Strings: build, join, split, 3 M pieces | 73 MB | 78 MB | 77 MB | 39 MB | 184 MB | 213 MB | 255 MB |
| Hash maps: 1.5 M updates, int and string keys | 32 MB | 38 MB | 46 MB | 27 MB | 27 MB | 165 MB | 157 MB |
| Sort 2 M integers | 88 MB | 91 MB | 112 MB | 39 MB | 48 MB | 61 MB | 54 MB |
| Objects: 3 M small objects | 62 MB | 66 MB | 62 MB | 25 MB | 90 MB | 183 MB | 179 MB |

### Every core: each language as it runs by default

| | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Start-up (prints 1) | 51 ms (50 ms–73 ms) | 52 ms (50 ms–70 ms) | 68 ms (67 ms–79 ms) | 50 ms (49 ms–61 ms) | 54 ms (51 ms–71 ms) | 100 ms (95 ms–0.11) | 81 ms (79 ms–90 ms) |

#### Whole run: median (IQR)

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 0.33 s (0.33–0.34) | 89 ms (84 ms–90 ms) | 0.75 s (0.74–0.76) | 83 ms (79 ms–99 ms) | 86 ms (79 ms–0.10) | 0.10 s (0.10–0.11) | 0.38 s (0.37–0.38) |
| Sum loop, 200 million steps | 0.85 s (0.85–0.86) | 73 ms (70 ms–80 ms) | 3.86 s (3.83–3.91) | 0.16 s (0.15–0.17) | 0.15 s (0.15–0.17) | 0.21 s (0.20–0.22) | 1.14 s (1.13–1.16) |
| Mandelbrot, 900 x 600 | 0.49 s (0.49–0.51) | 65 ms (64 ms–71 ms) | 1.99 s (1.94–2.01) | 0.10 s (97 ms–0.11) | 0.10 s (99 ms–0.11) | 0.14 s (0.13–0.15) | 0.59 s (0.58–0.61) |
| Sieve up to 10 million | 0.24 s (0.24–0.25) | 78 ms (77 ms–83 ms) | 0.79 s (0.78–0.81) | 74 ms (73 ms–81 ms) | 70 ms (68 ms–73 ms) | 0.11 s (0.11–0.11) | 0.34 s (0.33–0.35) |
| sqrt(a*a + b*b), 20 M values x 10 | 0.29 s (0.29–0.30) | 0.29 s (0.29–0.30) | 1.10 s (1.09–1.10) | 0.34 s (0.33–0.34) | 0.50 s (0.49–0.51) | 0.52 s (0.51–0.52) | n/a |
| exp, log and sin, 20 M values x 10 | 0.51 s (0.50–0.52) | 0.51 s (0.51–0.52) | 2.70 s (2.69–2.72) | 1.85 s (1.83–1.86) | 3.06 s (3.05–3.08) | 4.73 s (4.71–4.75) | n/a |
| Sum, norm and mean, 50 M values x 20 | 0.45 s (0.45–0.45) | 0.45 s (0.45–0.45) | 1.30 s (1.30–1.32) | 0.87 s (0.87–0.89) | 0.89 s (0.89–0.89) | 0.92 s (0.92–0.93) | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 0.16 s (0.15–0.17) | 0.15 s (0.15–0.17) | 0.22 s (0.21–0.23) | 3.88 s (3.86–3.93) | 3.84 s (3.82–3.92) | 5.47 s (5.44–5.51) | n/a |
| Strings: build, join, split, 3 M pieces | 0.86 s (0.86–0.87) | 0.81 s (0.81–0.82) | 0.73 s (0.72–0.74) | 0.22 s (0.22–0.24) | 0.22 s (0.21–0.22) | 0.29 s (0.28–0.29) | 3.58 s (3.57–3.59) |
| Hash maps: 1.5 M updates, int and string keys | 0.28 s (0.28–0.28) | 0.40 s (0.39–0.40) | 0.32 s (0.32–0.34) | 93 ms (92 ms–0.11) | 95 ms (94 ms–96 ms) | 0.19 s (0.19–0.20) | 0.86 s (0.86–0.87) |
| Sort 2 M integers | 0.27 s (0.27–0.28) | 0.23 s (0.23–0.24) | 0.97 s (0.95–0.99) | 0.17 s (0.17–0.19) | 0.19 s (0.19–0.19) | 0.24 s (0.24–0.26) | 0.81 s (0.80–0.81) |
| Objects: 3 M small objects | 0.63 s (0.62–0.63) | 0.88 s (0.87–0.89) | 0.72 s (0.71–0.72) | 0.15 s (0.15–0.15) | 0.12 s (0.12–0.12) | 0.11 s (0.11–0.12) | 0.38 s (0.38–0.39) |

#### Execution: median minus start-up

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 0.28 s | 37 ms | 0.68 s | 33 ms | 32 ms | 4 ms | 0.29 s |
| Sum loop, 200 million steps | 0.80 s | 21 ms | 3.79 s | 0.11 s | 100 ms | 0.11 s | 1.06 s |
| Mandelbrot, 900 x 600 | 0.44 s | 14 ms | 1.92 s | 51 ms | 47 ms | 42 ms | 0.51 s |
| Sieve up to 10 million | 0.19 s | 26 ms | 0.73 s | 24 ms | 17 ms | 8 ms | 0.26 s |
| sqrt(a*a + b*b), 20 M values x 10 | 0.24 s | 0.24 s | 1.03 s | 0.29 s | 0.45 s | 0.42 s | n/a |
| exp, log and sin, 20 M values x 10 | 0.46 s | 0.46 s | 2.63 s | 1.80 s | 3.01 s | 4.63 s | n/a |
| Sum, norm and mean, 50 M values x 20 | 0.39 s | 0.40 s | 1.24 s | 0.82 s | 0.83 s | 0.82 s | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 0.10 s | 0.10 s | 0.15 s | 3.83 s | 3.78 s | 5.37 s | n/a |
| Strings: build, join, split, 3 M pieces | 0.81 s | 0.76 s | 0.66 s | 0.17 s | 0.16 s | 0.19 s | 3.50 s |
| Hash maps: 1.5 M updates, int and string keys | 0.23 s | 0.34 s | 0.25 s | 44 ms | 42 ms | 88 ms | 0.78 s |
| Sort 2 M integers | 0.22 s | 0.18 s | 0.90 s | 0.12 s | 0.14 s | 0.14 s | 0.73 s |
| Objects: 3 M small objects | 0.58 s | 0.83 s | 0.65 s | 0.10 s | 66 ms | 13 ms | 0.30 s |

#### Peak memory

| Test | Globw | Globw JIT | Python | C++ | Go | Java | Java -Xint |
|---|---:|---:|---:|---:|---:|---:|---:|
| Recursive fib(35) | 16 MB | 18 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Sum loop, 200 million steps | 16 MB | 19 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Mandelbrot, 900 x 600 | 16 MB | 19 MB | 19 MB | 13 MB | 15 MB | 45 MB | 40 MB |
| Sieve up to 10 million | 25 MB | 29 MB | 99 MB | 14 MB | 26 MB | 56 MB | 50 MB |
| sqrt(a*a + b*b), 20 M values x 10 | 656 MB | 656 MB | 994 MB | 492 MB | 497 MB | 543 MB | n/a |
| exp, log and sin, 20 M values x 10 | 496 MB | 496 MB | 834 MB | 332 MB | 337 MB | 368 MB | n/a |
| Sum, norm and mean, 50 M values x 20 | 416 MB | 416 MB | 434 MB | 412 MB | 417 MB | 448 MB | n/a |
| Matrix multiply, 1200 x 1200 x 10 | 65 MB | 65 MB | 106 MB | 47 MB | 51 MB | 79 MB | n/a |
| Strings: build, join, split, 3 M pieces | 73 MB | 78 MB | 76 MB | 39 MB | 49 MB | 580 MB | 533 MB |
| Hash maps: 1.5 M updates, int and string keys | 33 MB | 38 MB | 46 MB | 27 MB | 28 MB | 111 MB | 104 MB |
| Sort 2 M integers | 88 MB | 91 MB | 112 MB | 39 MB | 59 MB | 64 MB | 56 MB |
| Objects: 3 M small objects | 62 MB | 66 MB | 62 MB | 25 MB | 42 MB | 132 MB | 128 MB |

### Lines of code

| Test | Globw | Python | C++ | Go | Java |
|---|---:|---:|---:|---:|---:|
| Recursive fib(35) | 10 | 7 | 9 | 9 | 8 |
| Sum loop, 200 million steps | 7 | 6 | 8 | 9 | 8 |
| Mandelbrot, 900 x 600 | 24 | 18 | 20 | 22 | 24 |
| Sieve up to 10 million | 24 | 17 | 16 | 23 | 15 |
| sqrt(a*a + b*b), 20 M values x 10 | 14 | 9 | 20 | 26 | 18 |
| exp, log and sin, 20 M values x 10 | 14 | 8 | 20 | 24 | 18 |
| Sum, norm and mean, 50 M values x 20 | 12 | 7 | 20 | 25 | 18 |
| Matrix multiply, 1200 x 1200 x 10 | 14 | 9 | 22 | 34 | 23 |
| Strings: build, join, split, 3 M pieces | 21 | 13 | 36 | 24 | 20 |
| Hash maps: 1.5 M updates, int and string keys | 25 | 17 | 28 | 29 | 25 |
| Sort 2 M integers | 14 | 10 | 16 | 19 | 16 |
| Objects: 3 M small objects | 22 | 12 | 19 | 16 | 22 |

### What the tables say

Plainly, wins and losses alike. The figures quoted are the one-core execution times
unless stated otherwise.

- **Globw's interpreter against Java's (`-Xint`), like for like.** Ahead on 6 of
  the 8 plain-code tests, level on one, behind on one. It is 1.3× faster on the sum loop, 1.2× on Mandelbrot,
  1.4× on the sieve, 3.4× on sorting, 3.4× on hash maps and 4.5× on strings. On
  `fib(35)` the two are level once start-up is taken out (0.27 s against 0.30 s);
  Globw's whole run is shorter because it starts faster. It is behind on objects,
  0.58 s against 0.30 s: creating an object costs more in Globw.
- **Globw's interpreter against CPython.** Faster on 7 of 8 plain tests (1.1× on
  objects up to 4.7× on the sum loop and 4.1× on sorting); slower on strings (0.80 s
  against 0.69 s), where CPython's `join`, `upper` and `split` are C.
- **The JIT.** On numeric plain code it is level with C++ and Go on one core (the sum
  loop 0.10 s against 0.10 s, Mandelbrot 56 ms against 46-49 ms, `fib` 34 ms against
  28 ms), and with every core it runs the plain loops in parallel by itself (the sum
  loop in 21 ms). On strings and sorting it changes little; on hash maps and objects
  it is **slower than the interpreter** (0.34 s against 0.23 s, 0.83 s against 0.58 s),
  because this code keeps leaving compiled code for the interpreter. That is a bug to
  fix, not a property of the design.
- **Everyday work.** On strings, hash maps, sorting and objects, C++, Go and Java
  (with its JIT) are 2-14× faster than Globw. Globw sits with Python here: ahead of
  it on sorting and maps, behind on strings. This is the main gap in Globw's
  performance today.
- **Arrays, one core against one core.** Globw's `nungw` is 1.9× faster than the C++
  loop on the reduction (SIMD) and 12× on the matrix multiply. On the matrix multiply
  it is also ahead of single-threaded OpenBLAS through NumPy (0.30 s against 0.37 s),
  the optimised baseline. But on the element-wise tests it is **slower** than C++
  (1.51 s against 0.28 s on `sqrt(a*a+b*b)`, 4.12 s against 1.77 s with
  `exp`/`log`/`sin`), and slower than NumPy too. Each operation makes a whole
  temporary array, where the C++ loop does everything in one pass, and Globw's
  `exp`, `log` and `sin` are slower than the C library's.
- **Arrays, every core.** With the cores it uses by default, Globw is ahead of the
  single-core C++, Go and Java loops and of NumPy on all four array tests. That shows
  what a Globw program gets without extra work. It does not show that Globw computes
  faster than C++: a C++ program with threads and SIMD, or with a BLAS library, would
  close most of the gap. That is why the one-core tables are there.
- **Memory.** On plain code Globw sits between C++ (13-39 MB) and Java (40-580 MB):
  16-88 MB. On the element-wise array tests it uses 30-50% more than C++ and Go
  (656 MB against 492 MB), for the same temporary arrays. Python with NumPy uses the
  most there.
- **Lines.** Python is the shortest everywhere. Globw takes 1-10 lines more than
  Python, for its `variables:` declarations (the price of types checked before the
  program runs), and fewer than C++, Go and Java on arrays.
- **Noise.** With 15 interleaved runs the interquartile ranges are a few percent of
  the median for almost every cell. The differences quoted above are well outside
  them; the `fib` interpreter result is the exception, and is reported as level.

## Globw with its JIT against Go, fairly

(Measured earlier the same day, with the method written under each table.)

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
the best of three; `report.py` rebuilds the tables from `full.py`'s raw CSVs and
`expected.py` works out the expected results.

## Caveats

These are honest, reproducible comparisons, not a lab. What they do not cover yet:

- **One machine.** One CPU, one operating system (Windows), one set of toolchains;
  other hardware will move the ratios. The raw CSVs and the commands above are there
  so anyone can measure their own.
- **No optimised C++ arrays.** The C++, Go and Java array programs are plain loops,
  without threads, explicit SIMD or a BLAS library; NumPy (OpenBLAS) is the only
  optimised numeric baseline. A C++ program with OpenBLAS or oneMKL would be a
  stronger reference for the matrix multiply.
- **Start-up is subtracted, not removed.** "Execution" is a difference of medians,
  not a measurement taken inside a warm process; JIT compilation time stays in it
  for Globw and Java.
- **No network, file or concurrency tests yet**, and no large real-world program:
  the twelve tests are small kernels.
- **No automated job.** A shared CI runner wobbles too much to compare runs; the
  point is the ratio (*Globw against the alternative on the same box*), not an
  absolute score.
