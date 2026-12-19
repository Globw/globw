# Changelog

## 1.52.0

- **A plain `end`** (Globw 0.1.8) is colored as a keyword, and Enter after
  `class`, `try`, `catch`, `always`, `match` and `when` indents the next line;
  `end`, `else`, `catch` and `always` move back by themselves.
- **Run with unusual folder names**: the file path is now quoted so that `$`,
  backticks and apostrophes stay part of the name. Before, a folder like
  `a$(calc)` broke Run or could even run a command.
- **Errors in a module in `libs/`** are shown in that file (they pointed to a
  file next to the program that did not exist); an error fixed in an imported
  module no longer stays underlined there.
- Module names are colored for the standard library as it is now (`units`,
  `constants`, `numbers`, `vec`, ...), no longer for the removed modules.
- Completion no longer offers `do` and `extends`, which are not Globw words.

## 1.51.0

- **Restricted Mode**: in a folder VS Code does not trust yet, `.gw` files are
  now recognized and colored (before, the whole extension was turned off and
  they showed as plain text). Nothing there starts `gw`: Run, the debugger,
  error checking, formatting, outline and built-in completion wait until the
  folder is trusted, then start in the same window. `globw.path` from an
  untrusted folder's settings is ignored.

## 1.50.0

- **`globw.runArgs`**: the options Run (F5) gives to `gw`, like `["--allow-run"]`
  to use `pylib`, or `--allow-read`, `--allow-write`, `--allow-net`. Only the
  known options are passed, and only from your user settings: a folder's own
  settings cannot grant permissions.

## 1.49.0

- **Run** stops the program still running from the previous Run (a loop that
  never ends) instead of queueing the new one behind it, where it started
  again every time the old one was stopped.

- Highlighting for the `pylib` module (Python's libraries, gw 0.1.8), and for
  `ui`, `ffi`, `model` and `jit`, which were missing. Completion and hover pick
  up the `pylib.*` functions from `gw --builtins`.

## 1.48.0

- **Debugger** (needs gw 0.1.6): breakpoints, step over / into / out, pause, the
  call stack and the variables of each frame (lists, dictionaries and objects
  expand), hover to see a variable's value, and a stop on any uncaught run-time
  error. Start it with the debug button in the editor title bar, or from
  *Run and Debug* (a `launch.json` can set permissions and the `input()` text).
- F5 keeps running the program, and inside a debug session it continues.
- Highlighting for `gpu3d` and `gpu3d_active` (3D on the graphics card, gw 0.1.6).

## 1.47.0

- **Outline** of a file's functions, classes, methods and fields (from
  `gw --symbols`), in the breadcrumb bar and the Outline view.
- **Go to Definition** (F12) for functions, procedures, classes and variables.
- **Completion** now also suggests the file's own functions, classes and
  variables, not only the built-ins.

## 1.46.0

- **Format Document** (`Shift+Alt+F`): re-indents a `.gw` file to canonical form
  through `gw fmt`.

## 1.45.0

- **Completion** for every built-in function (from `gw --builtins`) and the
  language keywords.
- **Hover** over a built-in shows its signature.
- Live errors now come through `gw --check --json` (structured diagnostics).

## 1.44.0 and earlier

- Syntax highlighting for `.gw` files.
- **Run** the current program (▶ button / **F5**) in an integrated terminal.
- **Live errors** underlined on open and on save, including errors in imported
  modules.
- A file icon for `.gw` files.
