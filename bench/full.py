"""Every benchmark in every language: speed, peak memory and lines of code.

For each test and language:
  speed   the median of 15 timed runs (after one warm-up run per program), with
          the interquartile range (the middle half of the runs). The runs are
          interleaved: each round runs every language once, in a new random order,
          so a slow minute of the machine hits all languages alike.
  start-up  a program that only prints 1 is timed the same way in every language;
          "execution" is the median time minus that start-up median.
  memory  the process's peak working set (the most RAM it held at once), read with
          GetProcessMemoryInfo on the finished process's handle.
  lines   lines of code in the source after its language's standard layout, blank
          lines and comments not counted.
Every output is checked against an expected value worked out independently (closed
forms, exact sums, known counts: see EXPECTED). Integers must match exactly, reals
to a relative 1e-9 (summation order changes the last digits).
Windows only (memory and CPU affinity). Build first: cpp\\build.bat, go\\build.bat,
startup\\build.bat and `javac -d java java\\*.java`.

    python full.py                 every test, every core allowed
    python full.py --single        every language held to one core (see below)
    python full.py fibb sieve      only these
    python full.py --runs 30       more timed runs
    python full.py --csv out.csv   the raw runs, one line each (default:
                                   results\\raw-multi.csv or results\\raw-single.csv)

--single: each process is created suspended, pinned to one logical CPU (affinity
mask), then started; and each runtime is told to use one thread (GOMAXPROCS=1,
OPENBLAS_NUM_THREADS=1, RAYON_NUM_THREADS=1, GLOBW_JIT_NO_PAR=1), so no language
gets parallel help.
"""
import csv
import ctypes
import ctypes.wintypes as wt
import os
import random
import re
import statistics
import subprocess
import sys
import time

import progress

HERE = os.path.dirname(os.path.abspath(__file__))
GW = os.path.join(HERE, "..", "target", "release", "gw.exe")
PY = sys.executable
CLANG_FORMAT = os.path.join(os.environ.get("ProgramFiles", "C:/Program Files"), "Microsoft Visual Studio", "2022", "Community", "VC", "Tools", "Llvm", "bin", "clang-format.exe")
# the usual style, with nothing squeezed onto one line
STYLE = ("{BasedOnStyle: Google, ColumnLimit: 100, AllowShortFunctionsOnASingleLine: None, "
         "AllowShortIfStatementsOnASingleLine: Never, AllowShortLoopsOnASingleLine: false, "
         "AllowShortBlocksOnASingleLine: Never}")


def real_java():
    """The JDK's own java.exe: the javapath one on Windows only launches it in another
    process, so its memory would be the launcher's."""
    r = subprocess.run(["java", "-XshowSettings:properties", "-version"], capture_output=True, text=True)
    for ln in r.stderr.splitlines():
        if ln.strip().startswith("java.home ="):
            return os.path.join(ln.split("=", 1)[1].strip(), "bin", "java.exe")
    return "java"


JAVA = real_java()

# file, Java class, label, plain code (True) or arrays (False)
TESTS = [
    ("fibb", "Fibb", "Recursive fib(35)", True),
    ("sumb", "Sumb", "Sum loop, 200 million steps", True),
    ("mandel", "Mandel", "Mandelbrot, 900 x 600", True),
    ("sieve", "Sieve", "Sieve up to 10 million", True),
    ("ew", "Ew", "sqrt(a*a + b*b), 20 M values x 10", False),
    ("trans", "Trans", "exp, log and sin, 20 M values x 10", False),
    ("reduce", "Reduce", "Sum, norm and mean, 50 M values x 20", False),
    ("matmul", "Matmul", "Matrix multiply, 1200 x 1200 x 10", False),
    ("strings", "Strings", "Strings: build, join, split, 3 M pieces", True),
    ("dict", "Dict", "Hash maps: 1.5 M updates, int and string keys", True),
    ("sort", "Sort", "Sort 2 M integers", True),
    ("alloc", "Alloc", "Objects: 3 M small objects", True),
]

# Expected outputs, worked out without any of the benchmarked programs:
EXPECTED = {
    "fibb": 9227465,                    # F(35)
    "sumb": 599999998,                  # sum of i mod 7, i = 1..2e8: 28571428 * 21 + (1+2+3+4)
    "mandel": 25974112,                 # the iteration count; no closed form: the plain-Python
                                        # program (an independent implementation) gives it
    "sieve": 664579,                    # pi(10^7), the number of primes up to ten million
    "ew": 2828426983324833.86,          # 10 * sqrt(2) * n(n-1)/2, n = 2e7 (50-digit decimal)
    "trans": 3801154301,                # 10 * (sum exp(i*1e-7) + log i + sin i), i = 1..2e7,
                                        # each sum exact (math.fsum), = 3801154300.81 rounded
    "reduce": 25004082482843391.39,     # 20 * (n(n-1)/2 + sqrt((n-1)n(2n-1)/6) + (n-1)/2), n = 5e7
    "matmul": 17280000000,              # 1200^3 * 10: every entry of ones x ones is 1200
    "strings": 11666400001200,          # direct sum of the piece lengths and the "K7" count
    "dict": 106250000205003,            # plain arrays indexed by the key, no hashing
    "sort": 766954530,                  # Python's sorted() over the same generator
    "alloc": 8100000,                   # the sum of (i * r) mod 7: plain arithmetic
}
# expected.py works all of these out again from scratch

STARTUP = ("startup", "Hello", "Process start-up (prints 1)")

# ---------------------------------------------------------------- Windows: memory, affinity
class PMC(ctypes.Structure):
    _fields_ = [
        ("cb", wt.DWORD), ("PageFaultCount", wt.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t), ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t), ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t), ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t), ("PeakPagefileUsage", ctypes.c_size_t),
    ]


_psapi = ctypes.WinDLL("psapi")
_psapi.GetProcessMemoryInfo.argtypes = [wt.HANDLE, ctypes.POINTER(PMC), wt.DWORD]
_kernel32 = ctypes.WinDLL("kernel32")
_kernel32.SetProcessAffinityMask.argtypes = [wt.HANDLE, ctypes.c_size_t]
_ntdll = ctypes.WinDLL("ntdll")
_ntdll.NtResumeProcess.argtypes = [wt.HANDLE]
CREATE_SUSPENDED = 0x4
# one logical CPU, not CPU 0 (which takes most of the system's interrupts)
ONE_CPU = 1 << 2
SINGLE_ENV = {"GOMAXPROCS": "1", "OPENBLAS_NUM_THREADS": "1", "RAYON_NUM_THREADS": "1", "GLOBW_JIT_NO_PAR": "1"}


def peak_memory(proc):
    """The peak working set of a finished process, in bytes (its handle is still open)."""
    c = PMC()
    c.cb = ctypes.sizeof(PMC)
    if not _psapi.GetProcessMemoryInfo(wt.HANDLE(int(proc._handle)), ctypes.byref(c), c.cb):
        return None
    return c.PeakWorkingSetSize


def run_once(cmd, env, single):
    t = time.perf_counter()
    if single:
        # pinned before its first instruction runs
        p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env,
                             creationflags=CREATE_SUSPENDED)
        h = wt.HANDLE(int(p._handle))
        if not _kernel32.SetProcessAffinityMask(h, ONE_CPU):
            p.kill()
            raise RuntimeError("could not pin the process to one CPU")
        _ntdll.NtResumeProcess(h)
    else:
        p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
    out, err = p.communicate()
    dt = time.perf_counter() - t
    mem = peak_memory(p)
    if p.returncode != 0:
        raise RuntimeError((err or out).strip()[:150])
    return dt, mem, out.strip()


# the progress bar (python progress.py, in another terminal): runs done / planned
TICK = {"done": 0, "total": 0}


def tick(item):
    TICK["done"] += 1
    progress.step(TICK["done"], TICK["total"], item)


class Series:
    """The runs of one program: times, peak memory, last output."""

    def __init__(self):
        self.times, self.mems, self.out, self.error = [], [], None, None

    def median(self):
        return statistics.median(self.times)

    def iqr(self):
        q = statistics.quantiles(self.times, n=4, method="inclusive")
        return q[0], q[2]


def measure_round_robin(programs, runs, single, raw, test):
    """programs: {language: (cmd, env)}. Warm-up once each, then `runs` rounds, each
    running every language once in a fresh random order. Returns {language: Series}."""
    res = {lang: Series() for lang in programs}
    live = []
    for lang, (cmd, env) in programs.items():
        if not os.path.exists(cmd[0]):
            res[lang].error = "not built"
            TICK["total"] -= runs + 1
            continue
        try:
            run_once(cmd, env, single)  # warm-up: file cache, JIT caches, CPU clocks
            tick(f"{test}, {lang} (warm-up)")
            live.append(lang)
        except (RuntimeError, FileNotFoundError) as e:
            res[lang].error = str(e)
            TICK["total"] -= runs + 1
            print(f"    {lang}: {e}", file=sys.stderr)
    for r in range(runs):
        order = live[:]
        random.shuffle(order)
        for lang in order:
            cmd, env = programs[lang]
            dt, mem, out = run_once(cmd, env, single)
            tick(f"{test}, {lang}, run {r + 1}/{runs}")
            s = res[lang]
            s.times.append(dt)
            s.mems.append(mem or 0)
            s.out = out
            raw.append((test, lang, r + 1, f"{dt:.6f}", mem or "", out))
    return res


# ---------------------------------------------------------------- lines of code
COMMENT = {".gw": "'", ".py": "#", ".cpp": "//", ".go": "//", ".java": "//"}


def formatted(path, ext):
    """The source in its language's standard layout: gofmt for Go, clang-format for
    C++ and Java; Python one statement a line (PEP 8: no `a; b`, no `if x: y`)."""
    text = open(path, encoding="utf-8").read()
    if ext == ".go":
        r = subprocess.run(["gofmt"], input=text, capture_output=True, text=True)
        return r.stdout if r.returncode == 0 else text
    if ext in (".cpp", ".java") and os.path.exists(CLANG_FORMAT):
        r = subprocess.run([CLANG_FORMAT, "--style=" + STYLE, "--assume-filename=x" + ext],
                           input=text, capture_output=True, text=True)
        return r.stdout if r.returncode == 0 else text
    if ext == ".py":
        out = []
        for ln in text.splitlines():
            ind = ln[:len(ln) - len(ln.lstrip())]
            m = re.match(r"(\s*(?:if|elif|else|for|while|def|with)\b[^#]*?:)\s*(\S.*)$", ln)
            if m and not ln.rstrip().endswith(":"):
                out += [m.group(1), ind + "    " + m.group(2)]
            elif ";" in ln and not ln.lstrip().startswith("#"):
                out += [ind + part.strip() for part in ln.split(";") if part.strip()]
            else:
                out.append(ln)
        return "\n".join(out)
    return text


def lines_of_code(path):
    if not path or not os.path.exists(path):
        return None
    ext = os.path.splitext(path)[1]
    text = formatted(path, ext)
    if ext in (".cpp", ".go", ".java"):
        text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    if ext == ".py":
        # the module docstring is a comment too
        text = re.sub(r'^\s*(""".*?"""|\'\'\'.*?\'\'\')', "", text, count=1, flags=re.S)
    mark = COMMENT[ext]
    return sum(1 for ln in text.splitlines() if ln.strip() and not ln.strip().startswith(mark))


def go_source(name):
    d = os.path.join(HERE, "go", name)
    if os.path.isdir(d):
        for f in os.listdir(d):
            if f.endswith(".go"):
                return os.path.join(d, f)
    return None


# ---------------------------------------------------------------- report
def correct(name, out):
    """Is a program's output the expected value? Integers exactly, reals to 1e-9."""
    want = EXPECTED.get(name)
    if want is None:
        return True
    try:
        got = float(out)
    except (TypeError, ValueError):
        return False
    if isinstance(want, int) and got.is_integer() and abs(got) < 2**53:
        return int(got) == want
    return abs(got - want) <= 1e-9 * max(1.0, abs(want))


def secs(t):
    return "n/a" if t is None else (f"{t:.2f} s" if t >= 0.1 else f"{t * 1000:.0f} ms")


def mb(b):
    return "n/a" if not b else f"{b / 1e6:.0f} MB" if b >= 1e7 else f"{b / 1e6:.1f} MB"


LANGS = ["Globw", "Globw JIT", "Python", "C++", "Go", "Java", "Java -Xint"]


def programs_for(name, cls, plain, env):
    no_jit = {**env, "GLOBW_NO_JIT": "1"}
    jit = {**env, "GLOBW_JIT": "1"}
    if name == "startup":
        d = os.path.join(HERE, "startup")
        p = {
            "Globw": ([GW, os.path.join(d, "hello.gw")], no_jit),
            "Globw JIT": ([GW, os.path.join(d, "hello.gw")], jit),
            "Python": ([PY, os.path.join(d, "hello.py")], env),
            "C++": ([os.path.join(d, "hello.exe")], env),
            "Go": ([os.path.join(d, "hello_go.exe")], env),
            "Java": ([JAVA, "-cp", d, cls], env),
            "Java -Xint": ([JAVA, "-Xint", "-cp", d, cls], env),
        }
        return p
    gw = os.path.join(HERE, name + ".gw")
    p = {
        "Globw": ([GW, gw], no_jit),
        "Globw JIT": ([GW, gw], jit),
        "Python": ([PY, os.path.join(HERE, name + ".py")], env),
        "C++": ([os.path.join(HERE, "cpp", name + ".exe")], env),
        "Go": ([os.path.join(HERE, "go", name + ".exe")], env),
        "Java": ([JAVA, "-cp", os.path.join(HERE, "java"), cls], env),
    }
    if plain:
        # Java's bytecode interpreter alone, like for like with Globw's VM (plain code only)
        p["Java -Xint"] = ([JAVA, "-Xint", "-cp", os.path.join(HERE, "java"), cls], env)
    return p


def sources(name, cls):
    return {
        "Globw": os.path.join(HERE, name + ".gw"), "Python": os.path.join(HERE, name + ".py"),
        "C++": os.path.join(HERE, "cpp", name + ".cpp"), "Go": go_source(name),
        "Java": os.path.join(HERE, "java", cls + ".java"),
    }


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    if "--lines" in args:
        # only the lines of code (quick: nothing runs)
        cols = ["Globw", "Python", "C++", "Go", "Java"]
        print("| Test | " + " | ".join(cols) + " |")
        for name, cls, label, _ in TESTS:
            src = sources(name, cls)
            print(f"| {label} | " + " | ".join(str(lines_of_code(src[c])) for c in cols) + " |")
        return
    runs = 15
    if "--runs" in args:
        i = args.index("--runs")
        runs = int(args[i + 1])
        del args[i:i + 2]
    single = "--single" in args
    if single:
        args.remove("--single")
    csv_path = os.path.join(HERE, "results", "raw-single.csv" if single else "raw-multi.csv")
    if "--csv" in args:
        i = args.index("--csv")
        csv_path = args[i + 1]
        del args[i:i + 2]
    env = {**os.environ, **(SINGLE_ENV if single else {})}
    tests = [t for t in TESTS if not args or t[0] in args]

    raw = []
    TICK["total"] = (runs + 1) * (len(programs_for(STARTUP[0], STARTUP[1], True, env))
                                  + sum(len(programs_for(n, c, p, env)) for n, c, _, p in tests))
    progress.step(0, TICK["total"], "start")
    print(f"{STARTUP[2]} ...", file=sys.stderr, flush=True)
    start = measure_round_robin(programs_for(STARTUP[0], STARTUP[1], True, env), runs, single, raw, "startup")
    results = []
    for name, cls, label, plain in tests:
        print(f"{label} ...", file=sys.stderr, flush=True)
        row = measure_round_robin(programs_for(name, cls, plain, env), runs, single, raw, name)
        bad = [lang for lang, s in row.items() if s.times and not correct(name, s.out)]
        results.append((name, cls, label, row, bad))

    os.makedirs(os.path.dirname(os.path.abspath(csv_path)), exist_ok=True)
    with open(csv_path, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["test", "language", "run", "seconds", "peak_bytes", "output"])
        w.writerows(raw)

    def cell_time(s):
        if not s.times:
            return "n/a"
        lo, hi = s.iqr()
        return f"{secs(s.median())} ({secs(lo)}–{secs(hi)})"

    def cell_exec(s, lang):
        st = start.get(lang)
        if not s.times or not st or not st.times:
            return "n/a"
        return secs(max(0.0, s.median() - st.median()))

    out = []
    mode = ("one core: every process pinned to one logical CPU, every runtime held to one thread"
            if single else "every core allowed")
    out.append(f"Mode: {mode}. Median of {runs} interleaved runs after a warm-up, start-up included; "
               "in brackets the interquartile range (the middle half of the runs). Raw runs: "
               f"`{os.path.relpath(csv_path, HERE)}`.\n")
    out.append("### Start-up (a program that prints 1)\n")
    out.append("| | " + " | ".join(LANGS) + " |")
    out.append("|---|" + "---:|" * len(LANGS))
    out.append("| Start-up | " + " | ".join(cell_time(start[l]) for l in LANGS) + " |")
    out.append("")
    tables = (
        ("Speed: whole run (median, IQR)", LANGS, lambda s, l, src: cell_time(s)),
        ("Execution: median minus start-up", LANGS, lambda s, l, src: cell_exec(s, l)),
        ("Peak memory", LANGS, lambda s, l, src: mb(max(s.mems)) if s.mems else "n/a"),
        ("Lines of code", ["Globw", "Python", "C++", "Go", "Java"], lambda s, l, src: str(lines_of_code(src.get(l)) or "n/a")),
    )
    for title, cols, pick in tables:
        out.append(f"### {title}\n")
        out.append("| Test | " + " | ".join(cols) + " |")
        out.append("|---|" + "---:|" * len(cols))
        for name, cls, label, row, bad in results:
            src = sources(name, cls)
            out.append(f"| {label} | " + " | ".join(pick(row.get(c, Series()), c, src) for c in cols) + " |")
        out.append("")
    wrong = [(label, bad) for name, cls, label, row, bad in results if bad]
    if wrong:
        for label, bad in wrong:
            out.append(f"**Wrong result** in {label}: {', '.join(bad)}")
    else:
        out.append("Every output matched its independently worked-out expected value.")
    print("\n".join(out))


if __name__ == "__main__":
    main()
