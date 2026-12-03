"""Every benchmark in every language: speed, peak memory and lines of code.

For each test and language:
  speed   median of 5 timed runs after one warm-up run (start-up included),
          with the spread (slowest / fastest - 1) so noisy results show;
  memory  the process's peak working set (the most RAM it held at once), as
          Windows records it for the finished process;
  lines   lines of code in the source: blank lines and comments not counted.
Every output is checked against Globw's. Windows only (the memory reading).
Build first: cpp\\build.bat, go\\build.bat and `javac -d java java\\*.java`.

    python full.py                 every test
    python full.py fibb sieve      only these
    python full.py --runs 9        more timed runs
"""
import ctypes
import ctypes.wintypes as wt
import os
import re
import statistics
import subprocess
import sys
import time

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
]


# ---------------------------------------------------------------- memory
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


def peak_memory(proc):
    """The peak working set of a finished process, in bytes (its handle is still open)."""
    c = PMC()
    c.cb = ctypes.sizeof(PMC)
    if not _psapi.GetProcessMemoryInfo(wt.HANDLE(int(proc._handle)), ctypes.byref(c), c.cb):
        return None
    return c.PeakWorkingSetSize


def run_once(cmd, env):
    t = time.perf_counter()
    p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
    out, err = p.communicate()
    dt = time.perf_counter() - t
    mem = peak_memory(p)
    if p.returncode != 0:
        raise RuntimeError((err or out).strip()[:150])
    return dt, mem, out.strip()


def measure(cmd, runs, env=None):
    """(median seconds, spread, peak bytes, output) or None when it cannot run."""
    if not os.path.exists(cmd[0]) and cmd[0] != "java":
        return None
    try:
        run_once(cmd, env)  # warm-up: file cache, JIT caches, CPU clocks
        res = [run_once(cmd, env) for _ in range(runs)]
    except (RuntimeError, FileNotFoundError) as e:
        print(f"    {os.path.basename(cmd[-1])}: {e}", file=sys.stderr)
        return None
    ts = [r[0] for r in res]
    return statistics.median(ts), max(ts) / min(ts) - 1, max(r[1] or 0 for r in res), res[-1][2]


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
def same(a, b):
    try:
        x, y = float(a), float(b)
        return abs(x - y) <= 1e-9 * max(1.0, abs(x), abs(y))
    except (TypeError, ValueError):
        return a == b


def secs(t):
    return "n/a" if t is None else (f"{t:.2f} s" if t >= 0.1 else f"{t * 1000:.0f} ms")


def mb(b):
    return "n/a" if not b else f"{b / 1e6:.0f} MB" if b >= 1e7 else f"{b / 1e6:.1f} MB"


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    runs = 5
    if "--lines" in args:
        # only the lines of code (quick: nothing runs)
        langs = [("Globw", lambda n, c: os.path.join(HERE, n + ".gw")), ("Python", lambda n, c: os.path.join(HERE, n + ".py")),
                 ("C++", lambda n, c: os.path.join(HERE, "cpp", n + ".cpp")), ("Go", lambda n, c: go_source(n)),
                 ("Java", lambda n, c: os.path.join(HERE, "java", c + ".java"))]
        print("| Test | " + " | ".join(l for l, _ in langs) + " |")
        for name, cls, label, _ in TESTS:
            print(f"| {label} | " + " | ".join(str(lines_of_code(f(name, cls))) for _, f in langs) + " |")
        return
    if "--runs" in args:
        i = args.index("--runs")
        runs = int(args[i + 1])
        del args[i:i + 2]
    tests = [t for t in TESTS if not args or t[0] in args]
    no_jit = {**os.environ, "GLOBW_NO_JIT": "1"}
    jit = {**os.environ, "GLOBW_JIT": "1"}
    langs = ["Globw", "Globw JIT", "Python", "C++", "Go", "Java", "Java -Xint"]
    results = []
    for name, cls, label, plain in tests:
        print(f"{label} ...", file=sys.stderr, flush=True)
        gw = os.path.join(HERE, name + ".gw")
        row = {
            "Globw": (measure([GW, gw], runs, no_jit), gw),
            "Globw JIT": (measure([GW, gw], runs, jit), gw),
            "Python": (measure([PY, os.path.join(HERE, name + ".py")], runs), os.path.join(HERE, name + ".py")),
            "C++": (measure([os.path.join(HERE, "cpp", name + ".exe")], runs), os.path.join(HERE, "cpp", name + ".cpp")),
            "Go": (measure([os.path.join(HERE, "go", name + ".exe")], runs), go_source(name)),
            "Java": (measure([JAVA, "-cp", os.path.join(HERE, "java"), cls], runs), os.path.join(HERE, "java", cls + ".java")),
            # Java's bytecode interpreter alone, like for like with Globw's VM (plain code only)
            "Java -Xint": (measure([JAVA, "-Xint", "-cp", os.path.join(HERE, "java"), cls], runs) if plain else None, None),
        }
        ref = row["Globw"][0][3] if row["Globw"][0] else None
        bad = [k for k, (m, _) in row.items() if m and ref is not None and not same(ref, m[3])]
        results.append((label, row, bad))

    out = []
    out.append(f"Median of {runs} runs after a warm-up, start-up included; ± is the spread between the fastest and slowest run.\n")
    out.append("Lines of code: the source in its language's standard layout (gofmt, clang-format, "
               "PEP 8 one statement a line), blank lines and comments not counted.\n")
    for title, pick in (
        ("Speed (median)", lambda m, src: f"{secs(m[0])} ±{m[1] * 100:.0f}%" if m else "n/a"),
        ("Peak memory", lambda m, src: mb(m[2]) if m else "n/a"),
        ("Lines of code", lambda m, src: str(lines_of_code(src) or "n/a")),
    ):
        cols = langs if title != "Lines of code" else [l for l in langs if l not in ("Globw JIT", "Java -Xint")]
        out.append(f"### {title}\n")
        out.append("| Test | " + " | ".join(cols) + " |")
        out.append("|---|" + "---:|" * len(cols))
        for label, row, bad in results:
            out.append(f"| {label} | " + " | ".join(pick(*row[c]) for c in cols) + " |")
        out.append("")
    for label, row, bad in results:
        if bad:
            out.append(f"**Different result** in {label}: {', '.join(bad)}")
    print("\n".join(out))


if __name__ == "__main__":
    main()
