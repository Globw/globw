"""A progress bar for long jobs (benchmarks, builds, anything in steps).

Whoever does the work writes its state to one small JSON file; anyone can watch it
live from another terminal:

    python progress.py                       watch: a live bar, until the job ends
    python progress.py phase 2 5 "Building"  phase 2 of 5 is starting
    python progress.py step 30 120 "fib, Go" 30 of the phase's 120 steps done
    python progress.py done                  the whole job is finished
    python progress.py fail "message"        the job stopped with an error

full.py updates it by itself on every process it runs. The file is
%TEMP%\\globw-progress.json (or $TMPDIR on other systems).
"""
import json
import os
import shutil
import sys
import tempfile
import time

FILE = os.path.join(tempfile.gettempdir(), "globw-progress.json")


def _read():
    try:
        with open(FILE, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


def _write(state):
    """Never fails the job it reports on: on Windows the file cannot be replaced
    while the watcher has it open, so this retries briefly, then gives up."""
    state["updated"] = time.time()
    tmp = FILE + ".tmp"
    for _ in range(20):
        try:
            with open(tmp, "w", encoding="utf-8") as f:
                json.dump(state, f)
            os.replace(tmp, FILE)
            return
        except OSError:
            time.sleep(0.01)


def phase(i, n, name):
    """Phase i of n starts (its steps start from zero)."""
    s = _read() if i > 1 else {"job_started": time.time()}
    s.update({"phase_i": i, "phase_n": n, "phase": name, "done": 0, "total": 0, "item": "",
              "phase_started": time.time(), "state": "running"})
    s.setdefault("job_started", time.time())
    _write(s)


def step(done, total, item=""):
    """Within the current phase: `done` of `total` steps finished, now on `item`."""
    s = _read()
    s.setdefault("phase_i", 1)
    s.setdefault("phase_n", 1)
    s.setdefault("phase", "")
    s.setdefault("job_started", time.time())
    if "phase_started" not in s or done == 0:
        s.setdefault("phase_started", time.time())
    s.update({"done": done, "total": total, "item": item, "state": "running"})
    _write(s)


def finish(state="done", message=""):
    s = _read()
    s.update({"state": state, "message": message})
    _write(s)


# ---------------------------------------------------------------- the watcher
def _clock(sec):
    sec = int(max(0, sec))
    return f"{sec // 3600}:{sec // 60 % 60:02d}:{sec % 60:02d}" if sec >= 3600 else f"{sec // 60}:{sec % 60:02d}"


def _bar(frac, width):
    frac = min(1.0, max(0.0, frac))
    full = int(frac * width)
    part = " ▏▎▍▌▋▊▉"[int((frac * width - full) * 8)] if full < width else ""
    return "█" * full + part + " " * (width - full - len(part))


def render(s, now):
    cols = shutil.get_terminal_size((100, 20)).columns
    width = max(10, min(50, cols - 40))
    if not s:
        return ["Nessun lavoro in corso (in attesa di " + FILE + ")"]
    i, n = s.get("phase_i", 1), s.get("phase_n", 1)
    done, total = s.get("done", 0), s.get("total", 0)
    in_phase = done / total if total else 0.0
    overall = ((i - 1) + in_phase) / n if n else 0.0
    elapsed = now - s.get("job_started", now)
    lines = [f"Globw · lavoro in corso   {_clock(elapsed)} trascorsi"]
    lines.append(f"Totale   {_bar(overall, width)} {overall * 100:5.1f}%  fase {i}/{n}")
    eta = ""
    if total and done:
        spent = now - s.get("phase_started", now)
        eta = f"  ~{_clock(spent / done * (total - done))} alla fine della fase"
    lines.append(f"Fase     {_bar(in_phase, width)} {done}/{total}{eta}")
    lines.append(f"  {s.get('phase', '')}")
    if s.get("item"):
        lines.append(f"  ora: {s['item']}"[:cols - 1])
    state = s.get("state")
    if state == "done":
        lines.append("  ✔ finito")
    elif state == "failed":
        lines.append(f"  ✘ interrotto: {s.get('message', '')}"[:cols - 1])
    elif now - s.get("updated", now) > 600:
        lines.append(f"  (nessun aggiornamento da {_clock(now - s['updated'])})")
    return lines


def watch():
    sys.stdout.reconfigure(encoding="utf-8")
    os.system("")  # turns on ANSI escapes in the Windows console
    shown = 0
    try:
        while True:
            s = _read()
            lines = render(s, time.time())
            if shown:
                sys.stdout.write(f"\x1b[{shown}F")
            for ln in lines:
                sys.stdout.write("\x1b[2K" + ln + "\n")
            for _ in range(shown - len(lines)):
                sys.stdout.write("\x1b[2K\n")
            sys.stdout.flush()
            shown = max(shown, len(lines))
            if s.get("state") in ("done", "failed"):
                return
            time.sleep(0.5)
    except KeyboardInterrupt:
        pass


def main():
    a = sys.argv[1:]
    if not a:
        watch()
    elif a[0] == "phase" and len(a) >= 4:
        phase(int(a[1]), int(a[2]), " ".join(a[3:]))
    elif a[0] == "step" and len(a) >= 3:
        step(int(a[1]), int(a[2]), " ".join(a[3:]))
    elif a[0] == "done":
        finish("done")
    elif a[0] == "fail":
        finish("failed", " ".join(a[1:]))
    else:
        print(__doc__)


if __name__ == "__main__":
    main()
