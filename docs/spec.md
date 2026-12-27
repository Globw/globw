# Globw — Language and Interpreter Specification

Date: 2026-10-13 (v1.1: explicit types)

## 1. Goal

Globw turns school-style pseudocode into a real, executable language.

- **Readable**: an exercise written the way it is written in class runs as-is.
- **Fast for an interpreted language**: types are declared and checked before running, and programs run on a register bytecode VM with type-specialized instructions.
- **Clear errors**, found as much as possible *before* the program runs.

Source files use the `.gw` extension. The executable is `globw.exe`. Implementation language: Rust.

## 2. Program structure

A program is a sequence of lines, **one statement per line**, in this order:

1. imports (`import ...`, see 6.12), optional;
2. global declarations (`global variables: ...`), optional;
3. main-program declarations (`variables: ...`);
4. `function` / `procedure` definitions and main-program statements, in any order. Main statements run top to bottom. A function can be called before its definition appears in the text.

Comments run from `'` to the end of the line. Blank lines are ignored.

Every block can be closed by a plain **`end`**, or by the longer form that names it (`end if`, `end loop`, `end function`, `end procedure`, `end class`, `end enum`, `end try`, `end match`). The two are the same; the long form helps when blocks are deeply nested, and a wrong one is an error (`end loop` cannot close an `if`).

```
global variables:
    counter as int

variables:
    n as int
    grades as int[5]

function double(x as int) as int
    return x * 2
end function

input(n)
output(double(n))
```

## 3. Lexical rules

- **Keywords are lowercase only**: `if`, `else`, `end`, `end if`, `while`, `for`, `from`, `to`, `step`, `repeat`, `end loop`, `function`, `end function`, `procedure`, `end procedure`, `return`, `global`, `break`, `continue`, `try`, `catch`, `always`, `fail`, `gives`, `and`, `or`, `not`, `div`, `mod`, `true`, `false`. `import`, `lazy` (at the start of a line) and `in` (in `for`) are keywords only where they are used that way.
  The same word in another case (`IF`, `If`) is not a keyword. It is treated as a name, and the resulting error suggests the lowercase form.
- **Declarations**: `variables:`, `as`, `of` and the type names `int`, `float`, `string`, `bool` are written in lowercase, exactly like that.
- **Built-in procedures and functions** are lowercase too (`input`, `output`, `length`, `window`, `rect`…). Keywords and the core statements (`input`, `output`, `length`, `append`, `remove`, `transform`, `keep`, `reduce`) are reserved. The other built-in names can be reused for a variable or a function of the program: its own definition then wins (a program with its own `sum` function calls that one, while its modules still get the built-in).
- **Identifiers**: letters (accented letters included), digits and `_`. They cannot start with a digit. They are case-sensitive.
- **Literals**: integers `42`, reals `3.14`, reals in scientific notation `6.022e23`, `1.989e30`, `1e-10` (the `e`/`E` exponent makes it a real), strings `"text"` (escapes `\"`, `\\`, `\n`), booleans `true` / `false`.
- **Compound assignment**: `x += e`, `x -= e`, `x *= e`, `x /= e` are short for `x = x + e` and so on, and work on an indexed target too (`nums[i] += 1`). As with `/`, `x /= e` produces a real, so it only fits a `float` variable (use `div` for integers).
- **List comprehension**: `[item for var in collection]` builds a list, with an optional filter `[item for var in collection if cond]` — e.g. `[x * 2 for x in nums]`, `[x for x in nums if x mod 2 == 0]`, `[uppercase(n) for n in names]`. As with `for ... in`, the loop variable must be declared in `variables:`. It iterates lists, arrays, dictionary keys and string characters.
- **`match`**: `match subject` with `when value` arms (several values with commas, `when a, b`), an optional `else`, closed by `end match`. Besides a value, a pattern can be a **range** `when a to b` (both ends included) or a **comparison** `when < 0`, `when >= 18` (`<`, `<=`, `>`, `>=`, `==`, `!=`); patterns mix with commas: `when < 0, > 100`. Each arm runs when `subject` matches one of its patterns; it is short for an `if` / else-if chain, so the subject is compared in each arm (match a variable or a simple value). Example: `match score` / `when 90 to 100` … / `when < 0, > 100` … / `when 0` … / `else` … / `end match`. Ranges work on text too (`when "a" to "f"`).
- **Constants**: `const NAME = value` names a fixed value — a number, text, or `true`/`false` (e.g. `const PI = 3.14159`, `const MAX = 100`, `const GREETING = "hi"`). The value is substituted wherever the name is used and the name cannot be assigned to. A `const` goes among the statements (after `variables:`) and must be declared before it is used.
- **String interpolation**: inside text, `${expr}` inserts a value — `"Hi ${name}, you have ${score + bonus} points"` is short for `"Hi " + name + ", you have " + score + bonus + " points"` (string `+` converts the value to text). A plain `{` is still literal, so regex and JSON text are unaffected; write `\$` for a literal dollar sign. **Formatting**: `${value:spec}` formats the value as `format(value, "spec")` does — `"${price:.2}"` → `3.14`, `"${total:,}"` → `1,234,567`, `"${ratio:.1%}"` → `45.7%`, `"${name:>8}"` right-aligned in 8 characters.
- **Conditional value**: `if(cond) a else b` is a value — `max = if(a > b) a else b`, `label = if(n == 1) "item" else "items"`. Only the chosen side is evaluated, so `if(d == 0) 0 else x div d` cannot divide by zero. Both sides must have the same type (an `int` and a `float` give a `float`); chains read naturally: `if(x < 0) "neg" else if(x == 0) "zero" else "pos"`. The `else` side extends to the end of the expression, as in Python.
- **Assignment** is `=`; equality is compared with `==`. A single `=` inside a condition is an error that suggests `==`, and `==` used as a statement is an error that suggests `=`.
- Source files are UTF-8. A BOM and Windows line endings (CRLF) are accepted.

## 4. Variables and types

### 4.1 Declarations

```
global variables:
    total as float

variables:
    price as float
    quantity, discount as int = 1, 0
    name as string = "Anna"
    ok as bool
    grades as int[10]
    grid as float[3, 4]
    names as list of string
    grid2 as list of list of int
    phone as dict of string to string
```

- `variables:` stands alone on its line. Each following line, **indented** more than the line where the block starts (the one with `variables:` or `global variables:`), declares one or more variables (separated by commas) and their type after `as`. The block ends at the first line that is not indented more, or that is not a declaration (an indented `x = 1` is simply the first statement). For indentation a tab counts as moving to the next multiple of 4 columns.
- **A first value** can follow the type: `count as int = 0`, `name as string = "Anna"`, `grades as list of int = [6, 7, 8]`. With several names the values go in the same order (`a, b as int = 10, 2` gives `a` 10 and `b` 2), and a single value goes to all of them (`x, y, z as float = 0`). Any other number of values is an error. The values are given when the scope starts, top to bottom, so a value may use a variable declared above it (`total as int = a + b`). Class fields can have one too (§6.13).
- Every variable used must be declared. A scope may have several `variables:` blocks, all at its top.
- `T[N]` is an array of N elements, where N is an integer literal > 0. An array or matrix can be as big as the memory allows (each side of a matrix up to 4,294,967,295); one that does not fit gives a run-time error at its declaration. `T[N, M]` is an N×M matrix. `list of T` is a dynamic list, initially empty. `dict of K to V` is a dictionary, initially empty.
- `global variables:` (only at the very start of the program) makes those variables visible everywhere, functions included. The main program's own variables are **not** visible inside functions.
- Inside a function or procedure, a `variables:` block declares local variables. A local variable with the same name as a global one hides it.
- Declaring the same name twice in a scope is an error. So is a main variable with the same name as a global, a variable named like a function, or a variable named like a built-in.
- The old form without types (`variables: a, b` on one line) is an error whose hint shows the new form.

### 4.2 Types

| Type | Values |
|---|---|
| `int` | 64-bit integers |
| `float` | 64-bit floating point numbers |
| `string` | text |
| `bool` | `true` / `false` |

Collections: `T[N]` (array), `T[N, M]` (matrix), `list of T` (list), `set of T` (set), `dict of K to V` (dictionary) and `tuple of (T1, T2, ...)` (tuple).

- Arrays and matrices contain simple values (one of the four types above).
- The elements of a list and the values of a dictionary can be of any type, collections included: `list of list of int`, `dict of string to list of string`, `dict of int to dict of string to float`… Collections can nest to any depth.
- Dictionary keys (K) are `int` or `string`.

- Every variable has the type it is declared with, for the whole program.
- An `int` value can go where a `float` is expected (assignment, argument, element, return): it is converted. Every other mismatch is an error before the program runs:
  `Error at line 9, column 6: "x" is an int, but here it gets a string`.
- In particular a `float` cannot go into an `int` (the hint suggests `div` for integer division).
- `input` converts the line it reads to the declared type of the variable.

### 4.3 Nothing: `none`

An object or function variable can hold `none`, meaning "no value / absent".

```
variables:
    friend as Person
friend = none
if(friend == none)
    output("no friend")
end if
```

- `none` is written where an object or function value is expected; test it with `== none` and `!= none`.
- `a == b` on two objects tells whether they are **the same object** (not two objects with equal fields); `!=` is the opposite. Walking a ring of nodes: `repeat` … `c = c.next` … `while(c != first)`.
- An object field of object type starts as `none` until it is set, so a chain of objects (a linked list, a tree) ends at `none`.
- Using `none` as if it were an object (a field or method) is a run-time error: `this object has no value (it is none)`. A `try` can catch it.
- Numbers, booleans, strings, lists and dictionaries are never `none`: they always have a value (lists and dictionaries start empty).

### 4.4 Values before use

- Reading a simple variable that, on some path through the program, might not have a value yet is an **error before the program runs**. This is a definite-assignment analysis, like Java or C#.
- `global` variables can get a value inside any procedure, so for them the check happens **at run time**: reading one that has no value yet stops the program with an error.
- Reading an array or matrix element that was never assigned is a **run-time error**.

## 5. Expressions

Precedence, from highest to lowest:

| Level | Operators |
|---|---|
| 1 | calls `f(...)`, indexing `v[i]`, `m[i, j]`, chained indexing `g[i][j]`, `keys(d)[1]` |
| 2 | unary `-`, `not` |
| 3 | `*`, `/`, `div`, `mod` |
| 4 | `+`, `-` |
| 5 | `==`, `!=`, `<`, `<=`, `>`, `>=` (cannot be chained: `a < b < c` is an error) |
| 6 | `and` |
| 7 | `or` |

- `/` always produces a `float`.
- `div` and `mod` work only on integers. `div` truncates toward zero, and `mod` takes the sign of the first operand (`-7 div 2` is -3, `-7 mod 2` is -1).
- `+` between two strings concatenates them. `string + number/boolean` (or the other way round) turns the other operand into text and concatenates.
- `==` and `!=` compare values of the same type; integers and reals can be compared with each other. `<`, `<=`, `>` and `>=` work on numbers and on strings (alphabetical order).
- `and` and `or` short-circuit.
- `int` overflow and division by zero are run-time errors.
- Parentheses `( )` group.
- A **list literal** `[a, b, c]` builds a new list. All its elements must have the same type (ints and floats mix as floats); `[]` is the empty list and fits any list. Literals nest: `[[1, 2], [3]]` is a list of lists of ints.
- `d[k]` is the value of key `k` in dictionary `d`; a key that is not in the dictionary is a run-time error (`key "Zoe" is not in the dictionary`).

## 6. Statements

### 6.1 Assignment
```
x = 5
grades[i] = 7
grid[i, j] = 0
```
A whole array or matrix can be assigned from another of the same element type and size: `b = a` **copies** the elements, so changing `b` later does not change `a` (a different size is a run-time error; for a parameter, the caller's array receives the copy). A whole list or dictionary can be assigned by reference, from a value of the same type: `words = split(s, " ")`, `row = [1, 2, 3]`. Characters of a string cannot be changed.

```
grid2[1][2] = 9          ' element 2 of the first inner list
phone["Anna"] = "123"    ' adds the key, or replaces its value
book["Anna"]["mail"] = "a@b.it"
```
Assigning to a dictionary key adds it if it is missing. Collections are shared by reference: after `append(grid2, row)`, changing `row` changes `grid2[length(grid2)]` too.

### 6.2 Conditionals
```
if(cond)
    ...
end if

if(cond)
    ...
else
    ...
end if

if(grade >= 8)
    output("great")
else
if(grade >= 6)
    output("pass")
else
    output("fail")
end if
```
- An `else` followed by `if(...)` on the same line, or on the next line **at the same indentation as the `else` (or less)**, forms an "else if", ignoring blank lines and comments in between. The whole chain is closed by **one** `end if`. An extra `end if` gives an error that explains this rule.
- An `if` on the line after `else` but **more indented** than it is a real nested `if`, the first statement of the else block, with its own `end if`.
- The condition must be `boolean`.

### 6.3 Loops
```
while(cond)                     ' repeats while cond is true
    ...
end loop

for(i from start to end)        ' bounds included, step 1
    ...
end loop

for(i from 10 to 0 step -2)
    ...
end loop

repeat                          ' runs at least once,
    ...                         ' then repeats while cond is true
while(cond)

for(x in collection)            ' each element of a list or array,
    ...                         ' each key of a dictionary,
end loop                        ' each character of a string

for(k, v in dictionary)         ' each key with its value
for(a, b in list_of_tuples)     ' each tuple, unpacked (§6.16)

break                           ' leaves the innermost loop
continue                        ' goes on with its next round
```
- In `for`:
  - `i` must be a declared `int` variable.
  - `start`, `end` and `step` are integers, evaluated once on entry. `step 0` is a run-time error.
  - With a positive step the loop runs while `i <= end`; with a negative step, while `i >= end`.
  - After the loop, `i` holds the first value that failed the test, as in C. If the loop never ran, it holds `start`.
- In `for(x in c)`:
  - `x` must be a declared variable whose type fits the elements (the keys, for a dictionary; one-character strings, for a string). An `int` element goes into a `float` variable.
  - Lists are visited by position while the position is within their current length, as in Python: elements appended during the loop are visited too. Dictionaries are visited in the order their keys were added, through a copy of the keys taken when the loop starts.
  - If the collection is empty the body never runs, and `x` keeps its previous state.
- `break` and `continue` work in every loop. In a `repeat`, `continue` goes to the `while(cond)` test.
- `end loop` closes `while` and `for`. `repeat` is closed by `while(cond)`.
- Inside a `repeat`, a `while(...)` line **at the same indentation as the `repeat` (or less)** closes it. A **more indented** one opens a normal `while ... end loop` loop inside the `repeat`.

### 6.4 Functions and procedures
```
function area(base as float, height as float) as float
    variables:
        result as float
    result = base * height / 2
    return result
end function

procedure fill(v as int[], value as int)
    ...
end procedure
```
- **Definition**:
  - Functions and procedures are defined only at top level, never nested. Recursion is allowed.
  - Parameters are local variables and do not go in `variables:`. Each parameter has a type: `name as T`, `name as T[]` (an array of any size), `name as T[,]` (a matrix of any size), `name as list of T` or `name as dict of K to V` (nesting included). Collections are passed by reference.
  - A `function` declares its return type after the parentheses: `) as T`, where T is a simple type, a list or a dictionary (`) as list of int`, `) as dict of string to list of int`). Arrays and matrices cannot be returned. A `procedure` has no return type.
  - A parameter can have a **default value**, written directly: `size as int = 10`, `name as string = "?"`, `items as list of int = []`. Parameters with a default come after those without. Every call gets a new copy of a default list.
- **Returning**:
  - A `function` must execute `return value` on every path. This is checked before the program runs.
  - A `procedure` may use a bare `return` to leave early.
- **Calling**:
  - Values can be passed by position or **by name**, as in Python: `area(height = 3, base = 4)`, `greet("Anna", mark = "?")`. Named values come after the positional ones. Parameters left out take their default value. Built-in functions take positional values only.
  - A `procedure` cannot be used inside an expression.
  - A `function` called as a statement on its own is allowed; its value is discarded.
- **Types**:
  - Each argument must match its parameter's type; an `int` argument is accepted for a `float` parameter. For arrays, matrices and lists the element type must be exactly the same.
  - Each `return` value must match the declared return type (an `int` is accepted for `float`).
- **Argument passing**: simple values are passed by copy. Arrays, matrices and lists are passed by reference, so changes are visible to the caller.

### 6.5 Input and output
```
input(a)                          ' reads one line and converts it to the type of a
input(a, b)                       ' reads one line per variable
input("How old are you? ", age)   ' asks first, on the same line, as Python's input
output("Sum: ", s)
```
- **`output`**:
  - Writes its arguments one after another, without separators, then a newline.
  - Reals are printed in the shortest form that represents them, always with a decimal point (`2.5`, `3.0`).
  - Booleans are printed as `true` / `false`.
  - Lists, arrays, matrices and dictionaries are printed as Python does: `[1, 2, 3]`, `['a', 'b']`, `[[1, 2], [3]]`, `{'Anna': 8, 'Luca': 6}`. Strings inside a collection are quoted; an array element with no value yet is printed `?`. `to_text(c)` gives the same text.
- **`input`**:
  - A **question** can come first, as in Python: `input("How old are you? ", age)` prints it without a newline, so the answer is typed on the same line, then reads into `age`. The question is any text that is not a variable (a literal, or an expression like `"Hi " + name + "? "`); `input(a, b)` still reads two variables. The answer is converted to the variable's declared type, unlike Python's `input`, which always gives text: `age as int` needs a whole number.
  - It can also read into an element: `input(grades[i])`.
  - For a `float` it accepts both `3.5` and `3,5`, but not `nan` or infinite values.
  - For a boolean it accepts `true` / `false` in any case.
  - Text that cannot be converted to the required type is a run-time error that says what was expected.

### 6.6 Built-in functions
| Name | Effect |
|---|---|
| `length(x)` | number of elements of an array/list, or of characters of a string (not usable on matrices) |
| `append(list, value)` | adds a value at the end of the list (procedure) |
| `remove(list, position)` | removes the element at that position, counting from 1 (procedure) |

Indices start at **1** for arrays, matrices, lists and strings. An out-of-range index is a run-time error.

### 6.7 Graphics window

A program can open **one** window and draw in it, game-style: each frame is drawn from scratch and then shown.

```
variables:
    x as float
x = 100
window(800, 600, "Demo")
while(open())
    clear("black")
    rect(x, 250, 50, 50, "red")
    if(key("RIGHT"))
        x = x + 4
    end if
    show()
end loop
```

| Command | Kind | Effect |
|---|---|---|
| `window(width as int, height as int, title as string)` | procedure | opens the window (a second call replaces it); the canvas starts black |
| `open()` | function → `bool` | `true` until the user closes the window |
| `show()` | procedure | shows what was drawn, reads keyboard and mouse, and waits so that frames run at about 60 per second |
| `clear(color as string)` | procedure | fills the whole canvas |
| `rect(x, y, width, height as float, color as string)` | procedure | filled rectangle; (x, y) is its top-left corner |
| `circle(x, y, radius as float, color as string)` | procedure | filled circle centered on (x, y) |
| `line(x1, y1, x2, y2 as float, color as string)` | procedure | 1-pixel line |
| `text(x, y as float, text as string, color as string)` | procedure | text in the current font; (x, y) is the top-left corner of the line |
| `font(name as string, size as int)` | procedure | chooses the font for the next `text` calls; works with or without a window (see below) |
| `text_width(text as string)` | function → `int` | width in pixels of the text in the current font |
| `key(name as string)` | function → `bool` | `true` while the key is held: `"A"`…`"Z"`, `"0"`…`"9"`, `"LEFT"`, `"RIGHT"`, `"UP"`, `"DOWN"`, `"SPACE"`, `"ENTER"`, `"ESCAPE"`, `"SHIFT"`, `"CTRL"` |
| `mouse_x()`, `mouse_y()` | function → `int` | mouse position inside the window |
| `click()` | function → `bool` | `true` while the left button is held |

- **Coordinates:** (0, 0) is the top-left corner, x grows to the right and y grows downwards. Coordinates are `float` (an `int` is accepted) and are rounded to pixels; whatever falls outside the canvas is cut off.
- **Colors:** one of the names `"black"`, `"white"`, `"red"`, `"green"`, `"blue"`, `"yellow"`, `"orange"`, `"purple"`, `"pink"`, `"cyan"`, `"gray"`, `"brown"`, `"lime"`, `"navy"`, `"teal"`, `"magenta"`, `"gold"`, `"silver"`, `"maroon"`, `"olive"`, `"darkgray"`, `"lightgray"` (case-insensitive), or `"#rrggbb"`.
- **Run-time errors:**
  - an unknown color or key name;
  - a drawing command, `show`, `key`, `mouse_x`, `mouse_y` or `click` used before `window` (the hint says to call `window(...)` first);
  - a non-positive window size.
  `open()` before `window` returns `false`.
- **Fonts:** `size` is the height in pixels, from 1 to 500. The `name` of `font` can be:
  - the family name of a font installed on your system, in any case, like `"Arial"`, `"Segoe UI"` or `"Comic Sans MS"` (on Linux and macOS the usual font directories are searched);
  - a font file ending in `.ttf`, `.otf` or `.ttc`, like `"fonts/MyFont.ttf"`; a relative path starts from the folder of the program;
  - `"pixel"`: the built-in 8×8 bitmap font, drawn at a multiple of 8 pixels.

  Vector fonts are drawn anti-aliased. Before any `font` call the font is the system default (Segoe UI on Windows, Helvetica on macOS, DejaVu Sans on Linux) at 20 pixels, or `"pixel"` at 16 if that font is missing. An unknown font or an unreadable file is a run-time error.
- **End of the program:** when the program ends while the window is still open, the last frame stays on screen until the user closes the window.

### 6.8 Dialog boxes

| Command | Kind | Effect |
|---|---|---|
| `message(text as string)` | procedure | message box with an OK button; waits for it |
| `confirm(question as string)` | function → `bool` | Yes/No box: `true` for Yes |
| `ask(question as string)` | function → `string` | input box; returns the text typed, or `""` if cancelled |

### 6.9 Other built-in functions

| Command | Kind | Effect |
|---|---|---|
| `rgb(r, g, b as int)` | function → `string` | the color `"#rrggbb"`; each value is clamped to 0…255 |
| `random(min, max)` | function → `int` or `float` | with two `int`s, a random integer from min to max included; with a `float` among them (`random(0, 2.5)`), a random `float` from min (included) to max (excluded); with no values, `random()`, a `float` from 0 (included) to 1 (excluded). A run-time error if min > max. Each run starts from a new seed |
| `time()` | function → `float` | seconds since the program started |
| `sin(degrees as float)`, `cos(degrees as float)` | function → `float` | sine and cosine of an angle in degrees |
| `sqrt(x as float)` | function → `float` | square root (run-time error if x < 0) |
| `round(x as float)` | function → `int` | nearest integer, halves away from zero (`round(2.5)` is 3, `round(-2.5)` is -3) |

Built-in procedures can only be used as statements, and built-in functions only inside expressions. Arguments follow the same rules as user functions (§6.4). All these names are reserved: they cannot be used for variables or user functions.

### 6.10 3D graphics

The graphics window can also show simple 3D scenes. The 3D commands draw into the same window as the 2D ones and need `window(...)` first.

```
variables:
    angle as float
angle = 0
window(800, 600, "3D")
camera(0, 2, -6, 0, -15)
while(open())
    clear("#101020")
    rotate(0, angle, 0)
    cube(0, 0, 0, 2, "orange")
    rotate(0, 0, 0)
    sphere(3, 0, 1, 0.8, "cyan")
    box(0, -1.5, 0, 20, 0.2, 20, "gray")
    angle = angle + 1
    show()
end loop
```

- **Space:** x grows to the right, y upwards and z forwards (away from the viewer). Units are arbitrary. All 3D arguments are `float` (an `int` is accepted).
- **Camera:** `camera(x, y, z, turn, tilt)` places the eye at (x, y, z).
  - `turn` is the horizontal direction in degrees: 0 looks towards +z, 90 towards +x.
  - `tilt` is the vertical angle in degrees: positive looks up.
  - Before any `camera` call the eye is at (0, 0, 0) looking towards +z.
  - The field of view is 60 degrees vertically. Anything closer than 0.1 to the eye, or behind it, is cut away.
- **Rotation:** `rotate(ax, ay, az)` sets the rotation, in degrees around the x, then y, then z axes, applied to every following `cube`, `box`, `sphere` and `model.draw` around its own center (a model turns around its origin). `rotate(0, 0, 0)` turns it off. It does not affect `triangle3d`.
- **Shapes:** each is filled with one color and shaded by a fixed light.

| Command | Effect |
|---|---|
| `cube(x, y, z, size, color)` | cube centered on (x, y, z) |
| `box(x, y, z, width, height, depth, color)` | box centered on (x, y, z); width along x, height along y, depth along z |
| `sphere(x, y, z, radius, color)` | sphere |
| `triangle3d(x1, y1, z1, x2, y2, z2, x3, y3, z3, color)` | one triangle, visible from both sides |

- **Depth:**
  - Every pixel remembers how far its 3D surface is, so nearer surfaces hide farther ones whatever the drawing order.
  - `clear` resets this memory.
  - 2D commands draw on top of whatever is already in the window and do not hide later 3D shapes.
- **Errors:** the same as for the 2D commands (§6.7). The camera and the rotation are reset when `window` opens a new window.
- **GPU:** when a window opens, the 3D is drawn on the graphics card if there is one, and by the processor otherwise. The picture is the same; with many shapes, or large ones, the graphics card is much faster.
  - `gpu3d(false)` keeps the 3D on the processor in every window, now and later; `gpu3d(true)` goes back to the graphics card where there is one.
  - `gpu3d_active()` is `true` if the current window draws its 3D on the graphics card.
  - Each time 2D drawing follows 3D, the 3D drawn so far is fetched from the graphics card. Draw the 3D of a frame first and the 2D (text, scores) after it: one fetch a frame instead of many.

**Speed.** `import jit` compiles the program's hot code to machine code while it runs: functions called often and loops that turn many times. Results and errors are exactly those of the interpreter; only the time changes (a recursive Fibonacci about 7 times faster). Import it in programs that compute a lot; a short program gains nothing from it.

With the JIT, plain `for` loops also run **on every core by themselves**, when that cannot change anything a program sees:

- a loop that adds integers into a variable (`total = total + ...`, `count = count + 1`) and otherwise only computes, reads arrays and branches. The result is exactly the sequential one: an overflow the loop would meet in order is found, and any error makes the loop run again in order and report the same error at the same line. Sums of `float` stay in order, since their last digits depend on it;
- a loop that fills arrays at its own position (`a[i] = ...`), when it does not read the arrays it writes and no `try` is around it.

Nothing to write for it: no threads, no locks. See `bench/README.md` in the repository for the measurements and the machine.

```
import jit
function fib(n as int) as int
    if(n < 2)
        return n
    end if
    return fib(n - 1) + fib(n - 2)
end function
output(fib(35))
```

**3D models.** The `model` module (`import model`) loads models made in Blender or other 3D programs, or builds them in the program, and draws them as often as wanted, anywhere, at any size and turned any way.

```
import model
variables:
    ship as int
    angle as float
window(800, 600, "Ship")
ship = model.load("ship.glb")
model.center(ship)
camera(0, 1, -6, 0, -10)
angle = 0
while(open())
    clear("#101020")
    rotate(0, angle, 0)
    model.draw(ship, 0, 0, 0, 2 / model.width(ship))
    angle = angle + 1
    show()
end loop
```

| Command | Effect |
|---|---|
| `model.load(path)` | loads a `.glb`, `.gltf`, `.obj` or `.stl` file and returns its number (`int`); needs `--allow-read` |
| `model.new()` | an empty model, to fill with `model.triangle`; returns its number |
| `model.triangle(m, x1, y1, z1, x2, y2, z2, x3, y3, z3, color)` | adds a triangle to model `m`, visible from both sides |
| `model.draw(m, x, y, z, scale)` | draws model `m` with its origin at (x, y, z), its size multiplied by `scale`, turned by `rotate` |
| `model.color(m, color)` | draws every triangle of `m` in one color; `model.color(m, "")` brings back the file's colors |
| `model.center(m)` | moves the origin of `m` to the middle of the model, so it turns around its middle |
| `model.triangles(m)` | the number of triangles (`int`) |
| `model.width(m)`, `model.height(m)`, `model.depth(m)` | the size of `m` along x, y and z (`float`) |

- **Files:**
  - glTF (`.glb`, or `.gltf` with its `.bin` and pictures next to it) keeps the whole scene of the file, with the position, rotation and size of each part. Colors come from the materials, the vertex colors and the base color texture (PNG or JPEG). Animations and skins are not played: the model is drawn as it stands.
  - `.obj` reads the colors (`Kd`) and textures (`map_Kd`) of the `.mtl` file it names. Faces with more than three corners are split into triangles.
  - `.stl` (binary or text) has no colors: it is light gray. STL files stand on z, so they are turned to stand on y.
- **Colors:** like every 3D shape, each triangle has one color; a textured triangle takes the color of the texture at its middle. Models with many small triangles look closest to the original.
- **Sides:** a triangle is seen only from its front, as the file says (glTF materials marked double-sided, and triangles added with `model.triangle`, are seen from both sides).
- **Numbers:** models are numbered from 1 in the order they are loaded or made. Using a number that is not a model is an error.

### 6.11 Standard library

Python-like functions, named in plain English in Globw's style. "Number" means `int` or `float`; "collection" means an array or a list (not a matrix). Positions count from 1. A collection argument is changed in place by the procedures that modify it.

**Conversions**

| Command | Result | Effect |
|---|---|---|
| `to_int(x)` | `int` | x is a string (`"42"`, spaces ignored), a float (truncated toward zero), an int or a bool (1/0); a string that is not a whole number is a run-time error |
| `to_float(x)` | `float` | x is a string (`"3.5"` or `"3,5"`) or a number |
| `to_text(x)` | `string` | any simple value, written as `output` writes it |
| `format(x, spec)` | `string` | `x` (a number, text or bool) formatted by `spec` = `[[fill]align][0][width][,][.precision][%]`: align `<` `>` `^` (numbers default right, text left), `0` zero-pads a number, `,` groups thousands, `.N` gives N decimals, `%` shows a percentage — e.g. `format(3.14159, ".2")` → `3.14`, `format(42, "05")` → `00042`, `format("ab", "*^6")` → `**ab**`. Also written `${x:spec}` inside text. |
| `char(code as int)` | `string` | the character with that Unicode code (`char(65)` is `"A"`) |
| `code(c as string)` | `int` | the Unicode code of the first character |
| `to_hex(n as int)`, `to_binary(n as int)` | `string` | `to_hex(255)` is `"ff"`, `to_binary(5)` is `"101"` |

**Math** (angles in degrees, as for `sin` and `cos`)

| Command | Result | Effect |
|---|---|---|
| `absolute(x)` | same as x | absolute value of a number |
| `minimum(a, b)`, `maximum(a, b)` | int if both are ints, else float | the smaller / larger of two numbers |
| `minimum(c)`, `maximum(c)` | element type | smallest / largest element of a collection of numbers or strings (run-time error if empty) |
| `power(base, exponent)` | `float` | base raised to exponent |
| `floor(x)`, `ceiling(x)`, `truncate(x)` | `int` | round down, up, toward zero |
| `round_to(x, digits as int)` | `float` | x rounded to that many decimal digits |
| `exponential(x)` | `float` | e to the power x |
| `logarithm(x)`, `logarithm(x, base)` | `float` | natural logarithm, or in the given base |
| `tan(a)`, `arcsin(x)`, `arccos(x)`, `arctan(x)`, `arctan2(y, x)` | `float` | tangent and inverse functions |
| `pi()` | `float` | 3.14159… |
| `random_float()` | `float` | the same as `random()`, kept for older programs |

**Strings**

| Command | Result | Effect |
|---|---|---|
| `uppercase(s)`, `lowercase(s)`, `trim(s)` | `string` | change case; remove spaces at both ends |
| `find(s, part)` | `int` | position of the first `part` in `s`, 0 if absent |
| `count(s, part)` | `int` | how many times `part` appears (not overlapping) |
| `replace(s, old, new)` | `string` | every `old` replaced by `new` |
| `split(s, separator)` | `list of string` | the pieces between separators; an empty separator splits into characters |
| `join(c, separator)` | `string` | the elements of a collection, as text, separated by `separator` |
| `starts_with(s, part)`, `ends_with(s, part)` | `bool` | |
| `substring(s, from, to)` | `string` | characters `from` to `to` included; positions outside the string are cut to it |
| `contains(s, part)` | `bool` | `part` appears in `s` |

**Collections**

| Command | Result | Effect |
|---|---|---|
| `sum(c)` | element type | sum of a collection of numbers |
| `contains(c, value)` | `bool` | the value is an element |
| `index_of(c, value)` | `int` | position of the first element equal to value, 0 if absent |
| `sort(c)` | procedure | sorts in increasing order (numbers, strings or bools) |
| `reverse(c)` | procedure | reverses the order |
| `insert(list, position, value)` | procedure | inserts before `position` (1 … length + 1) |
| `take_last(list)` | element type | removes and returns the last element (run-time error if empty) |
| `clear_list(list)` | procedure | removes every element |

`sum`, `contains`, `index_of`, `sort`, `join`, `minimum` and `maximum` work on collections of simple values; `length`, `append`, `remove`, `reverse`, `insert`, `take_last` and `clear_list` work on any list, nested ones included.

**Sets** (a `set of int` or `set of string`: unique values, no order kept for lookup but iterated in insertion order)

| Command | Result | Effect |
|---|---|---|
| `add(s, value)` | procedure | adds the value (nothing happens if already there) |
| `discard(s, value)` | procedure | removes the value (nothing happens if absent) |
| `contains(s, value)` | `bool` | the value is in the set |
| `length(s)` | `int` | how many values |
| `to_list(s)` | `list of T` | the values as a list, in insertion order |

`for(x in s)` goes through the values. A set is printed as `{1, 2, 3}`.

**Dictionaries**

| Command | Result | Effect |
|---|---|---|
| `length(d)` | `int` | number of keys |
| `has_key(d, key)` | `bool` | the key is in the dictionary |
| `get(d, key, default)` | value type | the value of the key, or `default` if it is missing |
| `remove_key(d, key)` | procedure | removes the key (run-time error if it is missing) |
| `keys(d)` | `list of K` | the keys, in the order they were first added |
| `values(d)` | `list of V` | the values, in the same order |

`input` cannot read into a dictionary or a list of lists: read into a variable, then assign it.

A list returned by a function (like `split` or `read_lines`) can be assigned to a list variable of the same type: `words = split(line_text, " ")`. Lists are assigned by reference.

**Files** (relative paths start from the folder of the program; text is UTF-8)

| Command | Result | Effect |
|---|---|---|
| `read_file(path)` | `string` | the whole file |
| `read_lines(path)` | `list of string` | one element per line, without line endings |
| `write_file(path, text)` | procedure | creates or replaces the file |
| `append_file(path, text)` | procedure | adds at the end, creating the file if needed |
| `file_exists(path)` | `bool` | |

A file that cannot be read or written is a run-time error that names it.

**System**

| Command | Result | Effect |
|---|---|---|
| `wait(milliseconds as int)` | procedure | pauses the program |
| `today()` | `string` | today's date, like `"2026-10-14"` |
| `now()` | `string` | the time, like `"16:05:09"` |
| `stop()` | procedure | ends the program at once (the window, if any, closes) |

All these names are reserved like the other built-ins. Globw does not provide Python's `map` and `filter` under those names — use a comprehension or a lambda (§6.15). Sets (§6.11), tuples (§6.16), classes (§6.13) and functions as values, including lambdas (§6.15), are all part of Globw.

**Programs written before 0.1.8.** The standard library was put in order in 0.1.8: the small modules with one or two functions each were gathered by subject, and the one-unit and one-constant modules became `units.convert` and `constants.value`. An old name is an error that says what to write now, and **`gw fix program.gw`** rewrites the program by itself: `circle.circumference(r)` becomes `geom.circle_circumference(r)`, `furlong.si(x)` becomes `units.convert(x, "furlong", "metre")`, `phi.value()` becomes `constants.value("golden_ratio")`, and the `import` lines follow. Strings and comments are left as they are, and so is a module of the program's own with an old name (`circle.gw` next to it or in `libs/`). What cannot be rewritten, like a function of a removed module, is listed with its line and left for you.

### 6.12 Modules and imports

Any `.gw` file can be imported by another one as a **module**. Imports go at the very start of the file:

```
import shapes                     ' shapes.gw, in the folder of the program
import statistics as st           ' with another name
from tools import mean, middle as mid
lazy import charts                ' loaded only when first used
lazy from sounds import beep

output(shapes.area(3, 4), " ", st.median(v), " ", mean(v))
shapes.calls = 0
```

- `import m` makes the functions, procedures and `global variables` of `m.gw` available as `m.name`. `import m as x` uses `x.name` instead. `from m import a, b as c` makes them available without the prefix. Several modules can go on one line: `import a, b as c`.
- A module is looked for next to the file that imports it, then in the folder of the main program. Module names cannot contain dots.
- A module is a normal program: its statements are its **start-up code**, which runs **once**, the first time the module is loaded. Its `variables:` (not global) are visible only to that start-up code; its `global variables` are visible to its own functions and, with the prefix, to the files that import it.
- A normal `import` loads the module where the import is written, in order. A **lazy import** (as in Python 3.15) loads it just before the first statement that uses it; a lazy module that is never used never runs. Whatever the kind of import, every file and module is **checked before the program starts**: an error in a lazy module is reported at once, not when it is first used.
- Circular imports are allowed, as in Python: a module that is already loading is not loaded again, so it may be used before its start-up code has finished.
- A module does not see the names of the program that imports it: pass values as parameters.
- Errors in a module name its file: `Error in shapes.gw at line 4, column 12: ...`.
- Errors: a module that does not exist, a name the module does not define, `m.name` without `import m`, a variable or function named like an imported module or name, an import after other statements, a module importing itself or the main program.

**Built-in modules.** Some modules are provided by Globw itself, backed by Rust
libraries and reinterpreted with Globw names. They are imported the same way,
with `import <name>`, but there is no `.gw` file to find:

```
import text          ' regular expressions
import hash          ' digests
import web           ' web requests
import data          ' JSON
import clock         ' dates and times
import encode        ' base64
```

- A built-in module is imported **plainly**: `import text` only, not `import text as t` nor `from text import ...`.
- Its functions are used with the module prefix, like any module: `text.matches(s, pattern)`.
- The built-in module names (`text`, `hash`, `web`, `data`, `clock`, `encode`) are not reserved: a file that does not import them can still use those words as its own names.

| Module | Function | Result | What it does |
|---|---|---|---|
| `text` | `text.matches(s, pattern)` | `bool` | whether `s` contains a match of the regular expression `pattern` |
| `text` | `text.find(s, pattern)` | `string` | the first match, or `""` if there is none |
| `text` | `text.all(s, pattern)` | `list of string` | every match, in order |
| `text` | `text.replace_all(s, pattern, with)` | `string` | `s` with every match replaced by `with` |
| `text` | `text.split(s, pattern)` | `list of string` | `s` split on every match of `pattern` |
| `text` | `text.count(s, pattern)` | `int` | how many matches of `pattern` are in `s` |
| `text` | `text.group(s, pattern, n)` | `string` | the n-th capture group of the first match (0 = the whole match), `""` if none |
| `hash` | `hash.sha256(s)` | `string` | the SHA-256 digest of `s`, as lowercase hexadecimal |
| `hash` | `hash.sha512(s)` | `string` | the SHA-512 digest of `s`, as lowercase hexadecimal |
| `web` | `web.get(url)` | `string` | fetches `url` over HTTP(S) and returns the reply body as text |
| `web` | `web.post(url, body)` | `string` | sends `body` with a POST request and returns the reply as text |
| `web` | `web.status(url)` | `int` | the HTTP status code of a GET to `url` (e.g. 200, 404) |
| `web` | `web.download(url, path)` | — | saves the bytes at `url` to the file `path` |
| `data` | `data.text(json, path)` | `string` | the value at `path` as text (a JSON string, number or bool) |
| `data` | `data.number(json, path)` | `float` | the value at `path`, which must be a JSON number |
| `data` | `data.flag(json, path)` | `bool` | the value at `path`, which must be a JSON true/false |
| `data` | `data.has(json, path)` | `bool` | whether `path` exists in the JSON |
| `data` | `data.size(json, path)` | `int` | how many elements the array or object at `path` has |
| `data` | `data.keys(json, path)` | `list of string` | the keys of the object at `path` |
| `data` | `data.to_json(value)` | `string` | the JSON text of a Globw value (number, string, bool, `none`, list, set or dictionary; nested too) |
| `data` | `data.pretty(json)` | `string` | the JSON re-formatted on several indented lines |
| `data` | `data.type(json, path)` | `string` | the kind at `path`: `"number"`, `"text"`, `"bool"`, `"list"`, `"object"` or `"none"` |
| `clock` | `clock.stamp()` | `int` | the current time as a Unix timestamp (seconds since 1970-01-01 UTC) |
| `clock` | `clock.format(stamp, pattern)` | `string` | a Unix timestamp written as **local** time with a date pattern |
| `clock` | `clock.parse(text, pattern)` | `int` | reads a local date-and-time written like `pattern` and returns its Unix timestamp |
| `encode` | `encode.base64(s)` | `string` | the Base64 of the text's bytes |
| `encode` | `encode.from_base64(s)` | `string` | the text decoded from Base64 (error if it is not valid Base64 or not text) |

- A bad regular expression, an unreachable address, a server error or a timeout (30 s for `web.get`) becomes an ordinary run-time error, so it can be handled with `try`/`catch`.
- In a `data` **path**, object members are written `name` or `.name` and array positions `[n]`, **1-based**: `"users[1].name"`. An empty path `""` is the whole document. Asking for the wrong kind of value (e.g. `data.number` on text), a missing path or invalid JSON is a catchable run-time error. `data.to_json` fails on values that have no JSON form (functions, objects, matrices). (For now each `data.*` call parses the JSON again; a pre-parsed handle is planned.)
- A `clock` **pattern** uses the usual date fields: `%Y` year, `%m` month, `%d` day, `%H` hour, `%M` minute, `%S` second (e.g. `"%Y-%m-%d %H:%M:%S"`). Timestamps are plain `int`s, so you can add or subtract seconds to do date arithmetic. An invalid pattern, or a text that does not match it, is a catchable run-time error.

There are more built-in modules, each imported the same way and each about one subject. Below, one row per module with its functions; their names read for themselves.

| Module | Purpose | Functions |
|---|---|---|
| `shell` | run a system command and get its output (its failure is a catchable error) | `run` |
| `env` | environment variables | `get`, `has`, `set` |
| `path` | parts of a file path (text only) | `join`, `name`, `stem`, `extension`, `parent`, `is_absolute` |
| `os` | the operating system | `name`, `arch`, `family` |
| `dir` | folders | `list`, `make`, `current`, `exists` |
| `file` | file operations | `size`, `copy`, `rename`, `modified`, `delete` |
| `tmp` | the system temporary folder | `path` |
| `args` | the arguments the program was started with | `count`, `get` |
| `csv` | one CSV line to or from a list of strings | `fields`, `line` |
| `math` | more maths: number functions, rounding, hyperbolic and other trigonometry, interpolation, activation and special functions (angles in degrees) | `gcd`, `lcm`, `factorial`, `is_prime`, `sign`, `hypot`, `clamp`, `cbrt`, `radians`, `degrees`, `normalize_angle`, `percent_of`, `percent_change`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `log2`, `log10`, `ln`, `sec`, `csc`, `cot`, `mod_pow`, `lerp`, `map_range`, `round_up`, `round_down`, `round_half_up`, `round_to_multiple`, `complex_abs`, `complex_arg`, `in_range`, `square_root`, `nth_root`, `compare`, `clamp_int`, `square`, `cube`, `isqrt`, `cycle_index`, `discriminant`, `quadratic_root1`, `quadratic_root2`, `wrap`, `smoothstep`, `step`, `sinc`, `sigmoid`, `relu`, `softsign`, `gauss`, `erf`, `gamma`, `wrap_int`, `floor_div`, `hypot3`, `fraction_part`, `whole_part`, `reciprocal`, `log1p`, `expm1`, `approx_equal`, `proportion`, `round_bankers`, `clamp01`, `cerp`, `gcd3`, `lcm3`, `haversin`, `versin`, `coversin`, `exsec`, `excosec`, `chord`, `stirling`, `logit`, `softplus`, `gudermannian` |
| `numbers` | whole numbers: primes, sequences, digits, bases and Roman numerals, number theory | `to_base`, `from_base`, `to_roman`, `from_roman`, `ordinal`, `fibonacci`, `next_prime`, `nth_prime`, `combinations`, `permutations`, `triangular`, `square_number`, `cube_number`, `catalan`, `tetrahedral`, `is_even`, `is_odd`, `divisible`, `digit_sum`, `digit_count`, `reverse_digits`, `collatz_steps`, `is_perfect`, `is_armstrong`, `is_palindrome`, `scientific`, `fraction_to_decimal`, `simplify_fraction`, `divisor_count`, `divisor_sum`, `totient`, `digital_root`, `harmonic`, `geometric_sum`, `arithmetic_sum`, `abbreviate`, `collatz_peak`, `is_happy`, `is_abundant`, `is_deficient`, `polygonal`, `pronic`, `pentagonal`, `hexagonal`, `star`, `lucas`, `tribonacci`, `padovan`, `primorial`, `prime_count`, `prev_prime`, `coprime`, `amicable` |
| `bits` | bitwise operations on ints, bytes and nibbles, and logic on bools | `and`, `or`, `xor`, `not`, `left`, `right`, `ones`, `bool_xor`, `implies`, `nand`, `nor`, `high_nibble`, `low_nibble`, `high_byte`, `low_byte`, `swap16`, `swap32`, `next_pow2`, `is_pow2`, `align_up`, `align_down`, `gray`, `from_gray`, `reverse` |
| `geom` | areas, perimeters, surfaces and volumes of shapes | `circle_area`, `rect_area`, `triangle_area`, `sphere_volume`, `cube_volume`, `slope`, `hypotenuse`, `triangle_heron`, `is_right_triangle`, `circle_circumference`, `circle_diameter`, `rect_perimeter`, `rect_diagonal`, `sphere_surface`, `cylinder_volume`, `cylinder_surface`, `cone_volume`, `cone_surface`, `trapezoid_area`, `ellipse_area`, `ellipse_perimeter`, `pentagon_area`, `hexagon_area`, `polygon_angle`, `polygon_area`, `pyramid_volume`, `prism_volume`, `torus_volume`, `cuboid_volume`, `cuboid_surface`, `annulus_area`, `ppi`, `aspect_ratio`, `tetrahedron_volume`, `tetrahedron_surface`, `octahedron_volume`, `parallelogram_area`, `rhombus_area`, `sector_area`, `sector_arc`, `ellipsoid_volume`, `ngon_perimeter`, `ngon_apothem`, `frustum_volume`, `incline_degrees`, `incline_percent` |
| `vec` | 2D and 3D vectors and points, polar coordinates, rotation | `length`, `dot`, `angle`, `length3`, `dot3`, `distance`, `manhattan`, `distance3`, `midpoint`, `polar_to_x`, `polar_to_y`, `polar_to_r`, `polar_to_angle`, `rotate_x`, `rotate_y` |
| `geo` | coordinates on the Earth and web-map tiles | `distance`, `compass`, `bearing`, `mercator_y`, `tile_x`, `tile_y` |
| `units` | convert between units of measure (see below) | `convert`, `kind`, `list` |
| `constants` | named mathematical and physical constants (see below) | `value`, `list` |
| `str` | more text tools: case styles, padding, checks, counting, distances between texts | `human_size`, `repeat`, `reverse`, `pad_left`, `pad_right`, `center`, `title`, `snake`, `camel`, `kebab`, `slug`, `is_digit`, `is_alpha`, `is_space`, `is_upper`, `is_lower`, `is_palindrome`, `count_words`, `count_lines`, `count_chars`, `count_vowels`, `truncate`, `truncate_words`, `indent`, `strip_prefix`, `strip_suffix`, `mask`, `mask_middle`, `initials`, `acronym`, `reverse_words`, `first_word`, `last_word`, `normalize_spaces`, `is_anagram`, `quote`, `wrap`, `yes_no`, `capitalize`, `swap_case`, `count_consonants`, `rotate_left`, `rotate_right`, `zfill`, `remove_spaces`, `digits_only`, `letters_only`, `remove_vowels`, `constant_case`, `dot_case`, `path_case`, `sentence_case`, `dedup`, `expand_tabs`, `hamming`, `levenshtein`, `soundex`, `syllables`, `average_word`, `reading_minutes`, `plural` |
| `encode` | encodings and simple ciphers: Base64, Base32, hex, URL, HTML, Morse, NATO, Caesar, Vigenère, ROT13, run-length | `base64`, `from_base64`, `hex`, `from_hex`, `url`, `from_url`, `morse`, `from_morse`, `caesar`, `from_caesar`, `rot13`, `nato`, `atbash`, `vigenere`, `from_vigenere`, `rot47`, `binary`, `from_binary`, `base32`, `from_base32`, `html`, `from_html`, `rle`, `from_rle`, `rot5`, `a1z26`, `from_a1z26` |
| `hash` | digests and checksums of a text | `sha256`, `sha512`, `crc32`, `fnv`, `djb2`, `sdbm`, `adler32` |
| `valid` | format checks | `email`, `integer`, `number`, `luhn`, `isbn`, `ipv4`, `mac`, `hex_color`, `url`, `ean_check_digit`, `card_type` |
| `pick` | randomness and ids: dice, coins, choices from a list, tokens, passwords, UUIDs | `uuid`, `dice`, `dice_many`, `coin`, `between`, `chance`, `token`, `password`, `nanoid`, `otp`, `lorem`, `shuffle`, `choice`, `sample` |
| `color` | `#rrggbb` colors | `hex`, `gray`, `invert`, `random`, `luminance`, `contrast` |
| `stats` | statistics and probability | `mean`, `median`, `stdev`, `letter_grade`, `mean2`, `geometric_mean2`, `harmonic_mean2`, `gpa`, `curve`, `zscore`, `normalize`, `prob_and`, `prob_or`, `prob_not`, `odds_to_prob`, `prob_to_odds`, `binomial_pmf`, `poisson_pmf`, `normal_cdf`, `normal_pdf`, `coefficient_variation`, `standard_error`, `margin_error` |
| `finance` | money: interest, loans, taxes, discounts, margins, ratios | `add_tax`, `remove_tax`, `simple_interest`, `compound_interest`, `loan_payment`, `tip`, `tip_total`, `discount`, `discount_saved`, `roi`, `format`, `savings`, `depreciation`, `to_cents`, `from_cents`, `markup_price`, `markup_margin`, `monthly_rate`, `annual_rate`, `growth`, `rule72`, `annuity`, `breakeven`, `profit`, `profit_margin`, `commission`, `weekly_wage`, `overtime_wage`, `inflation_adjust`, `split_bill`, `cagr`, `pv`, `fv`, `effective_rate`, `real_return`, `debt_ratio`, `current_ratio`, `roe`, `eps`, `pe_ratio` |
| `health` | body measures and exercise | `bmi`, `bmi_category`, `max_heart_rate`, `heart_zone`, `bmr_men`, `bmr_women`, `glucose_mmol`, `glucose_mgdl`, `ideal_weight`, `tdee`, `daily_water`, `dosage`, `bsa`, `waist_hip`, `target_hr`, `calories_walking`, `calories_running`, `vo2max` |
| `physics` | mechanics, waves, optics, gravity and space | `force`, `kinetic`, `momentum`, `wave_frequency`, `wavelength`, `wave_period`, `gravity_on`, `speed`, `travel_time`, `travel_distance`, `quake_energy`, `final_velocity`, `kinematic_distance`, `projectile_range`, `projectile_max_height`, `projectile_flight_time`, `pendulum_period`, `spring_period`, `spring_force`, `lens_focal`, `lens_diopter`, `buoyancy`, `specific_gravity`, `heat_energy`, `efficiency`, `work`, `moment`, `impulse`, `doppler`, `escape_velocity`, `orbit_period`, `redshift`, `lorentz`, `half_life`, `decay`, `g_force`, `gear_ratio`, `fall_velocity`, `fall_distance`, `gravity_force`, `schwarzschild`, `orbital_velocity`, `surface_gravity`, `magnification`, `focal_from_radius`, `optical_power`, `snell`, `energy_mass`, `photon_energy`, `de_broglie`, `coulomb`, `angular_frequency`, `period`, `frequency`, `light_time`, `sound_distance`, `sound_time` |
| `elec` | electricity and circuits | `voltage`, `current`, `resistance`, `resistors_series`, `resistors_parallel`, `capacitors_series`, `capacitors_parallel`, `range`, `solar_watts`, `battery_runtime`, `led_resistor`, `power`, `energy`, `capacitor_charge`, `inductor_energy`, `rc_time`, `reactance_c`, `reactance_l`, `resonance` |
| `chem` | chemistry | `ph`, `concentration_from_ph`, `molarity`, `moles`, `mass`, `dilution`, `poh`, `percent_yield`, `gas_pressure`, `density`, `atoms`, `moles_from_atoms` |
| `music` | notes, tempo and decibels | `gain_to_db`, `db_to_gain`, `bpm_to_ms`, `ms_to_bpm`, `add_decibels`, `note_frequency`, `cents`, `semitones_between`, `transpose`, `bpm_to_hz`, `hz_to_bpm`, `cents_to_ratio`, `ratio_to_cents` |
| `weather` | weather indexes | `wind_chill`, `heat_index`, `dew_point`, `beaufort`, `emissions`, `humidex` |
| `ease` | easing curves for animation, `t` from 0 to 1 (Robert Penner's: `in`, `out` and `in_out` of `quad`, `cubic`, `quart`, `quint`, `sine`, `expo`, `circ`, `back`, `elastic`, `bounce`) | (30 curves) |

Most of these are plain functions whose errors (a bad number, a missing file, a value of the wrong kind) are catchable with `try`/`catch`. `shell`, `env.set`, `dir.make`, `file.copy`/`rename`/`delete` change the computer or the environment, by design: Globw does not forbid a capability just because it is powerful.

**Units of measure (`units`).** One function converts between any two units of the same kind:

```
import units
output(units.convert(5, "mile", "km"))        ' 8.04672
output(units.convert(100, "C", "F"))          ' 212.0
output(units.convert(5, "min/km", "km/h"))    ' 12.0 (a running pace)
```

- About 550 units of 32 kinds: length, mass, volume, area, time, speed, temperature, pressure, energy, power, force, data, data rate, angle, frequency, fuel economy, density, flow, torque, acceleration, charge, illuminance, radioactivity, doses, viscosity, magnetic field and more, historical and regional units included (`furlong`, `cubit`, `zolotnik`, `shaku`, `amphora_roman`).
- A name is found whatever its case, spaces, `_` or `-`; `meter` and `liter` are read as `metre` and `litre`, and a plural `s` is understood (`"Square Feet"` is `squarefoot`). Common short names work too: `m`, `km`, `cm`, `mm`, `in`, `ft`, `mi`, `kg`, `g`, `lb`, `oz`, `l`, `ml`, `gal`, `s`, `min`, `h`, `km/h`, `mph`, `C`, `F`, `K`, `kWh`, `hp`, `psi`, `bar`, `MB`, `GiB`, `Mbps`, `deg`, `rad`, `Hz`, `mpg`, `l/100km` and more.
- Written as text in the program, the names are checked **before it runs**: an unknown unit (with the closest name: `did you mean furlong?`) or two units of different kinds (`"metre" is a unit of length and "kilogram" a unit of mass`) is an error at its place. Names computed while the program runs are checked then, as a catchable error.
- The result has 12 significant digits, as precise as the factors: `units.convert(1, "inch", "cm")` is `2.54`.
- `units.kind(name)` is the kind of a unit (`"mass"`); `units.list(kind)` lists the units of a kind, or all of them for `""`.

**Constants (`constants`).** `constants.value(name)` is a named constant, found the same way as a unit: mathematical ones (`pi`, `e`, `tau`, `golden_ratio`, `sqrt2`, `ln2`, `euler_gamma`, `catalan`, `apery`, `feigenbaum_delta`, …), physical ones in SI units (`speed_of_light`, `planck`, `boltzmann`, `avogadro`, `gravitational`, `elementary_charge`, `electron_mass`, `standard_gravity`, `speed_of_sound`, …) and the surface gravity of the planets and moons (`gravity_moon`, `gravity_mars`, …). `constants.list()` gives every name.

**Collections, charts, tables, iterators.**

- `counter` — `counter.items(list)`, `counter.chars(s)`, `counter.words(s)` tally into a dictionary (like Python's `Counter`).
- **Charts:** `chart` — `chart.line(list, path)`, `chart.bars(list, path)`, `chart.scatter(xs, ys, path)` write an SVG plot to a file (like matplotlib's `savefig`). Paths use `/` (a Globw string cannot hold a lone `\`).
- **Tables (CSV, light pandas):** `table` — `table.headers(csv)`, `table.column(csv, name)`, `table.numbers(csv, name)`, `table.rows(csv)`, `table.mean(csv, name)`, `table.sum(csv, name)`. The first CSV line is the header.
- **Iterators (like itertools, over a string's characters):** `iter` — `iter.combinations(s, k)`, `iter.permutations(s, k)`, `iter.product(a, b)` return a `list of string`.
- **Random over lists:** `pick.shuffle(list)` (in place), `pick.choice(list)` (one element), `pick.sample(list, k)` (a new list of k distinct elements).
- **Timestamp maths:** `clock.add(stamp, seconds)`, `clock.diff(a, b)`.

**The array engine (`nungw`).** For heavy number crunching, `nungw of float` is a
first-class type: an N-dimensional array of floats kept in contiguous memory and
worked on across every CPU core. `import nungw` to use it. The usual operators
work element-wise, and `g[i]` reads an element (1-based). (The name is Globw's own
take on the idea a tool like NumPy covers.)

```
import nungw
variables:
    a, c as nungw of float
a = nungw.range(10000000)            ' 0, 1, 2, ... as a fast float array
c = nungw.sqrt(a) * 1.5 - a / 3.0    ' operators work element-wise (fused)
output(c[1], " ", nungw.sum(c))      ' index (1-based) and a reduction
```

- **Operators:** `a + b`, `a - b`, `a * b`, `a / b` between two nungws, and between a
  nungw and a number (`a * 2.0`, `100.0 - a`), all element-wise, giving a new nungw.
- **Indexing:** `g[i]` reads the i-th float (1-based). `nungw.set(g, i, v)` writes one.

| Function | Purpose |
|---|---|
| `nungw.range(n)`, `nungw.zeros(n)`, `nungw.fill(n, v)`, `nungw.of(list)` | build one |
| `nungw.size(g)`, `nungw.get(g, i)`, `nungw.set(g, i, v)`, `nungw.to_list(g)` | inspect, read, change, read back |
| `nungw.save(g, path)`, `nungw.load(path)` | keep an array in a file, with its shape, and read it back exactly (e.g. a trained network's weights). Need `--allow-write` / `--allow-read` |
| `nungw.read_image(path)` | a PNG or JPEG picture as a `[height, width, 3]` array of its red, green and blue values, 0 to 255. Needs `--allow-read` |
| `nungw.read_bytes(path, skip, count)` | `count` bytes of a file after the first `skip`, as numbers 0 to 255: images, binary datasets. A name ending in `.gz` is unpacked first. Needs `--allow-read` |
| `nungw.sqrt/square/abs(g)` | element-wise, giving a new array (same as the operators) |
| `nungw.exp/exp2/expm1/log/log2/log10/log1p(g)` | exponentials and logarithms, element-wise |
| `nungw.sin/cos/tan/asin/acos/atan(g)`, `nungw.sinh/cosh/tanh/asinh/acosh/atanh(g)` | trigonometry and hyperbolics, element-wise |
| `nungw.floor/ceil/round/trunc/sign/cbrt/recip/neg(g)`, `nungw.degrees/radians(g)` | rounding (round ties to even, like NumPy), sign, cube root, reciprocal, negation, angle conversion |
| `nungw.pow(a, b)`, `nungw.atan2(a, b)`, `nungw.hypot(a, b)`, `nungw.mod(a, b)`, `nungw.maximum(a, b)`, `nungw.minimum(a, b)` | binary element-wise between two nungws |
| `nungw.sum/mean/max/min(g)`, `nungw.dot(a, b)`, `nungw.sum_squares(g)`, `nungw.norm(g)` | reductions to a single number |
| `nungw.prod/var/std/median/ptp(g)`, `nungw.argmax(g)`, `nungw.argmin(g)` | more statistics (`var`/`std` are population; `argmax`/`argmin` give the 1-based position) |
| `nungw.matmul(a, b)` | matrix product using the arrays' 2-D shapes: `a` is `m`×`k`, `b` is `k`×`n`, result `m`×`n`. The explicit form `nungw.matmul(a, rows, inner, b, cols)` is still there for flat arrays |
| `nungw.matmul_ta(a, b)` | product with the first matrix transposed: `aᵀ · b` (no explicit transpose). Explicit form: `nungw.matmul_ta(a, a_rows, a_cols, b, b_cols)` |
| `nungw.matmul_tb(a, b)` | product with the second matrix transposed: `a · bᵀ` (no explicit transpose). Explicit form: `nungw.matmul_tb(a, a_rows, inner, b, b_rows)` |
| `nungw.solve(a, n, b)`, `nungw.inv(a, n)`, `nungw.det(a, n)`, `nungw.transpose(a, rows, cols)` | linear algebra on a flat row-major matrix (LU with partial pivoting): solve `A x = b`, inverse, determinant, transpose. Each also has a shape-aware form that drops the dimensions: `nungw.solve(a, b)`, `nungw.inv(a)`, `nungw.det(a)`, `nungw.transpose(a)` (likewise `eigvals_sym`, `eigvecs_sym`, `singular_values`, `svd_u`, `svd_v`, `lstsq`) |
| `nungw.fft(a)`, `nungw.ifft(c)`, `nungw.cabs(c)` | FFT of a real array → complex, inverse FFT, and magnitudes; a complex array is interleaved `[re, im, re, im, ...]` |
| `nungw.shape(g)`, `nungw.ndim(g)`, `nungw.reshape(g, [dims])` | a nungw is N-dimensional: read its shape, its number of dimensions, or give it a new shape |
| `nungw.at(g, i, j, ...)` | read one element by N-dimensional index (1-based) |
| `nungw.sum_axis / mean_axis / max_axis / min_axis / prod_axis(g, axis)` | reduce along one dimension (0-based `axis`), removing it |
| `nungw.argmax_axis(g, axis)`, `nungw.argmin_axis(g, axis)` | the 1-based position of the largest / smallest value along a dimension, removing it: for a network's output, `nungw.argmax_axis(scores, 1)` gives each row's answer |
| `nungw.relu(g)`, `nungw.softmax(g, axis)` | for neural networks: negative values to 0; and each slice along `axis` turned into positive numbers adding up to 1 |
| `nungw.rand(n)`, `nungw.randn(n)`, `nungw.eye(n)` | random uniform `[0, 1)`, standard-normal, and the n×n identity |
| `nungw.cumsum(g)`, `nungw.cumprod(g)`, `nungw.sort(g)`, `nungw.argsort(g)` | running sum/product, sorted values, and the 1-based sort order (all flattened) |
| `nungw.clip(g, lo, hi)`, `nungw.concat(a, b)`, `nungw.where(cond, a, b)` | clamp to a range; join two arrays (flat); pick from `a` where `cond` ≠ 0, else `b` |
| `nungw.concat_axis(a, b, axis)`, `nungw.slice(g, start, stop)`, `nungw.rows(a, start, stop)` | join two arrays along a dimension (vstack/hstack); take a 1-based inclusive flat slice; take a 1-based inclusive range of rows of a 2-D matrix, keeping the shape (handy for mini-batches) |
| `nungw.eigvals_sym(a, n)`, `nungw.eigvecs_sym(a, n)` | eigenvalues (ascending) and the matching eigenvectors (as the columns of an `n×n` matrix) of a symmetric matrix, so `A = V·diag(λ)·Vᵀ` |
| `nungw.singular_values(a, m, n)`, `nungw.svd_u(a, m, n)`, `nungw.svd_v(a, m, n)` | the thin SVD of an `m×n` matrix: the `r = min(m,n)` singular values (descending), the left singular vectors `U` (`m×r`) and the right singular vectors `V` (`n×r`), so `A = U·diag(σ)·Vᵀ` |
| `nungw.lstsq(a, m, n, b)` | the least-squares solution of `A x ≈ b` |

A nungw is **N-dimensional**: it carries a shape, and element-wise binary operators
**broadcast** like NumPy (shapes align from the right; a size-1 dimension repeats).
`matmul` and `transpose` give 2-D results.

The linear algebra and FFT are pure Rust (no LAPACK), so they run everywhere Globw
does, the WebAssembly playground included.

A nungw is a value: a temporary made by an operator frees itself when it is no
longer used, so loops do not leak. The reductions `sum_squares`, `norm` and `dot`
are **fused** — one pass over memory, no temporary array. Being a value, a nungw
can be a function parameter or a return type, and a `list of nungw of float` holds
several — handy for the weight matrices of a neural network, say.

**Fusion.** An element-wise expression assigned to a nungw, like
`c = nungw.sqrt(a) * 1.5 - a / 3.0`, is compiled into **one** kernel that runs in a
single parallel pass with no temporary arrays — not one pass per operator. The
kernel is **SIMD-vectorized** (four lanes at a time), across every core. Fusion
covers the arithmetic operators, `sqrt`/`square`/`abs`, and the unary math and
activation functions (`exp`, `log`, `sin`, `tanh`, `sign`, `neg`, `recip`, …), so a
whole activation chain such as `nungw.tanh(h + b)` collapses into one pass.

**Speed.** On a 10-million element array, against NumPy (16 cores):
- `nungw.sum_squares(a)` runs in ~0.36 ms, vs NumPy `np.sum(a**2)` ~14 ms and `np.einsum` ~2 ms.
- the fused expression `nungw.sqrt(a) * 1.5 - a / 3.0` runs in ~6 ms, vs ~37 ms for the same NumPy expression (~6x).

Globw wins because the arrays are contiguous unboxed floats, the expression is
fused and SIMD-vectorized across every core, while NumPy's element-wise operations
are single-threaded and build temporaries. Compiling each kernel to machine code
(a JIT) could take it further still, close to the memory-bandwidth limit.

For **matrix multiplication** (`nungw.matmul`), Globw uses an optimized BLAS when
one is available — exactly as NumPy does — and otherwise a cache-blocked,
multi-threaded pure-Rust kernel. Point the `GLOBW_BLAS` environment variable at an
OpenBLAS (or compatible) shared library, or put `openblas.dll` next to the program,
and `nungw.matmul` calls it.

On a 2000×2000 product (f64): with the same OpenBLAS that NumPy ships, Globw
runs in ~25 ms against NumPy's ~22 ms — **a tie**. Without a BLAS, the built-in
kernel does it in ~39 ms. So on linear algebra Globw matches NumPy when it has the
same library, and stays within ~2× on its own.

**Reproducibility.** The figures here were measured on an **AMD Ryzen 7 9800X3D
(8 cores / 16 threads), 32 GB RAM, Windows 11, Rust 1.99, Python 3.14 with NumPy
2.5.4** (both current), with a release build, using the suite in `bench/full.py`
in the repo (2026-12-03; the machine, the method and every table, with memory and
lines of code, are in `bench/README.md`). On that machine the array tests run
element-wise ~3.7×, transcendental functions ~5.2× and reductions ~3× faster than
NumPy, and the matrix multiply ~1.4× faster; the interpreter alone runs the plain
tests ~1.4–3.2× faster than CPython. Results depend on the CPU, the core count, the
Python/NumPy versions and the BLAS in use, so run `bench/full.py` on your own
machine to see your numbers.

There is also a **GPU backend** (in the release binaries; builds from source have it
unless they leave out the `gpu` feature). Call `nungw.gpu(true)` to switch it on; it returns whether a usable GPU was found, and
routes large matrix products to a WGSL compute shader (f32). It is off by default,
and small work stays on the CPU, where it is faster.

For heavier work you can keep arrays **resident** on the device: `nungw.to_gpu(a)`
uploads an array (on a computer with no usable GPU it leaves the array on the CPU,
so the same program still runs), `nungw.to_cpu(g)` brings it back, and in between a chain of
operations stays in GPU memory with no round-trips — matrix products (including the
transposed forms used in backprop), the fused element-wise kernels (with
broadcasting and activations), and the reductions (`sum`/`mean`/`max`/`min`/`prod`,
both whole-array and along an axis). A neural-network layer like
`nungw.tanh(nungw.matmul(x, w) + b)`, and a softmax built from `max_axis`, `exp` and
`sum_axis`, run entirely on the GPU. The device uses f32,
so results differ from the CPU's f64 by roughly one part in ten million; over very
long chains that error compounds, so keep f64 on the CPU when you need the
precision. On a resident chain of 1024² matrix products this backend measured
~2–3× an OpenBLAS CPU; a single isolated operation is slower on the GPU than on the
CPU, because moving the data costs more than the work saved.

**Databases (`db`).** `import db` gives a real SQL database, backed by SQLite
(the same engine behind Python's `sqlite3`). A connection is an `int` handle.

```
import db
import data
variables:
    c, n as int
    rows as string
c = db.open("shop.db")               ' a file, or ":memory:" for a temporary one
n = db.run(c, "create table if not exists items (name text, price real)")
n = db.run(c, "insert into items values ('pen', 1.5), ('book', 9.0)")
rows = db.query(c, "select name, price from items order by price")
output(data.text(rows, "[1].name"), " costs ", data.number(rows, "[1].price"))
db.close(c)
```

- `db.open(path)` opens (creating it if needed) a SQLite file — or `":memory:"` — and returns a connection handle. Data in a file **persists** between runs.
- `db.run(c, sql)` runs a statement (`create`/`insert`/`update`/`delete`) and returns the number of rows changed.
- `db.value(c, sql)` runs a query and returns the first column of the first row as text (`""` if there are no rows) — handy for counts and single values.
- `db.query(c, sql)` runs a query and returns the whole result as a **JSON** array of row objects, which you read with the `data` module (`data.size`, `data.text(rows, "[1].name")`, …).
- `db.close(c)` closes the connection.
- SQL errors, a bad query or a closed handle become catchable run-time errors. (The SQL is sent as written; build it carefully.)

**Web server (`serve`).** `import serve` runs an HTTP server. It is synchronous:
the program takes one request at a time and answers it, so there are no callbacks.

```
import serve
import data
variables:
    s as int
    req, path as string
s = serve.start(8080)                 ' listen on 127.0.0.1:8080
while(true)
    req = serve.wait(s)               ' blocks until a request arrives
    path = data.text(req, "path")
    if(path == "/hello")
        serve.reply(s, 200, "<h1>Hello from Globw!</h1>")
    else
        serve.reply(s, 404, "not found")
    end if
end loop
```

- `serve.start(port)` starts listening on `127.0.0.1:port` and returns a server handle.
- `serve.wait(s)` blocks until a request arrives and returns it as **JSON**, read with the `data` module:
  `{"method":…, "path":…, "route":…, "query":{…}, "body":…}`. `path` is the URL as sent
  (`/api/roll?sides=20`); `route` is the path without the query, decoded (`/api/roll`);
  `query` holds the query parameters, decoded (`data.text(req, "query.sides")` → `"20"`).
- `serve.reply(s, status, body)` answers the current request with HTML.
- `serve.reply_as(s, status, type, body)` answers with any content type — for a JSON API:
  `serve.reply_as(s, 200, "application/json", data.to_json(result))`.
- `serve.file(s, dir, path)` answers with the file `path` names inside the folder `dir`,
  with the right content type (HTML, CSS, JS, JSON, images, fonts, wasm, audio, video):
  `/` and folders serve their `index.html`, a missing file is a 404, and `..` is refused
  (403). It needs `--allow-read` for `dir` as well as `--allow-net`.
- `serve.stop(s)` stops the server.
- One request is "current" between `wait` and a reply; reply before the next `wait`.
- A typical web interface: the look in a folder of HTML/CSS/JS served with `serve.file`,
  the logic as a few JSON routes answered with `serve.reply_as`. See
  `examples/demos/webui.gw` (and the `ui` module below to open it).

**Web UI (`ui`).** `import ui` opens a web page in the browser, so you can build
a graphical interface with HTML and CSS and keep the logic in Globw: serve the
page (and small data endpoints) with `serve`, then open it with `ui`.

- `ui.open(url)` opens `url` in the user's default browser.
- `ui.app(url)` opens it as a chromeless "app" window (Chrome, Edge, Chromium or
  Brave) if one is found, otherwise falls back to the default browser.
- `ui.serve(dir, port)` serves a whole folder of static files (HTML, CSS, JS,
  images, fonts) on `127.0.0.1:port` with the right content types, opens the
  browser on it, and keeps serving (this call does not return). `/` serves
  `index.html`; `..` is refused. One line turns a folder into a running web app.
- `ui.open`/`ui.app` need `--allow-run`; `ui.serve` also reads files and opens a
  socket, so it needs `--allow-run --allow-read --allow-net`. For a dynamic UI
  (with data endpoints) use `serve` instead; see `examples/demos/webui.gw`.

**Background processes (`proc`).** `import proc` runs other programs at the same
time — concurrency at the level of the operating system (Globw's own code stays
single-threaded, so this does not share memory; it runs separate programs in
parallel and collects their output).

```
import proc
variables:
    a, b as int
a = proc.start("curl -s https://example.com")   ' both start at once
b = proc.start("curl -s https://example.org")
output(proc.wait(a))                              ' then collect each result
output(proc.wait(b))
```

- `proc.start(command)` starts a command in the background and returns a handle; it returns immediately.
- `proc.done(h)` is `true` once the command has finished (a non-blocking check).
- `proc.wait(h)` blocks until it finishes and returns its output; a non-zero exit is a catchable error carrying the error output.
- `proc.kill(h)` stops it.

Three 2-second commands started together finish in about 2 seconds, not 6 — they really run at the same time.

**GUI widgets (`gtq`, inspired by Qt).** `import gtq` adds buttons, checkboxes and
sliders to the graphics window. It is **immediate mode**: inside the usual
`while(open()) … show() end loop`, you draw each widget every frame and it tells
you what the user did.

```
import gtq
variables:
    on as bool
    vol as float
on = false
vol = 50
window(400, 250, "My app")
while(open())
    clear("#1e293b")
    gtq.panel(20, 18, 360, 52, "#334155")
    gtq.label(34, 36, "A little GUI", "#e2e8f0")
    if(gtq.button(34, 95, 150, 38, "Click me"))
        output("clicked")
    end if
    on = gtq.checkbox(210, 104, "On", on)      ' returns the new state
    vol = gtq.slider(34, 185, 330, vol, 0, 100) ' returns the new value
    show()
end loop
```

- `gtq.panel(x, y, w, h, color)` draws a filled rectangle (a background).
- `gtq.label(x, y, text, color)` draws text.
- `gtq.button(x, y, w, h, label)` draws a button and returns `true` on the frame it is clicked.
- `gtq.checkbox(x, y, label, checked)` draws a checkbox and returns its new checked state (give it back the value each frame).
- `gtq.slider(x, y, w, value, min, max)` draws a slider and returns its new value while dragged.
- `gtq.radio(x, y, label, selected)` — a radio button; returns `true` on the frame it is clicked (give it `selected` to draw the filled state).
- `gtq.toggle(x, y, label, on)` — a switch; returns its new on/off state.
- `gtq.progress(x, y, w, value, max)` — a progress bar.
- `gtq.separator(x, y, w)` — a horizontal divider line.
- `gtq.groupbox(x, y, w, h, title)` — a titled frame.
- `gtq.spinbox(x, y, value, step, min, max)` — a number field with − / + buttons; returns the new value.
- `gtq.selector(x, y, w, "a,b,c", index)` — a combo that cycles through the comma-separated options on click; returns the new index.
- `gtq.textbox(x, y, w, h, current)` — a text field you type into: click (or Tab) to focus it, then type. It has a blinking caret and supports the usual editing — arrows, Home/End, Ctrl+arrows by word, Shift to select (or drag with the mouse), Backspace/Delete (Ctrl: a whole word), Ctrl+A select all, Ctrl+C/X/V copy/cut/paste with the system clipboard, Ctrl+Z/Y undo/redo. Returns the text after this frame (give it back each frame). Tab / Shift+Tab move the focus between fields in drawing order; a click elsewhere drops it.
- `gtq.textarea(x, y, w, h, current)` — a multi-line text area: the same editing as `textbox`, plus Enter for a new line, Up/Down and Page Up/Down, Ctrl+Home/End, and a vertical scroll that follows the caret and the mouse wheel (with a scrollbar when the text is taller than the area). Returns the text after this frame.
- `gtq.listbox(x, y, w, h, items, selected)` — a scrolling list of `items` (a `list of string`). Click or use the arrows, Home/End and Page Up/Down to select (after a click or Tab gives it the focus); typing a letter jumps to the next item starting with it; the mouse wheel scrolls. `selected` and the result are 1-based indices (0: nothing selected).
- `gtq.table(x, y, w, h, headers, rows, selected)` — a table: `headers` is a `list of string`, `rows` a `list of list of string`. Columns size to their content; clicking a header sorts by that column (numbers as numbers), clicking again reverses it. The selection works as in `listbox`, and the index always refers to the **original** row of `rows`, also when the table is sorted.
- `gtq.activated()` — `true` on the frame a list or table row is double-clicked or gets Enter (to "open" it).
- `gtq.menubar(menus)` — a menu bar along the top of the window. `menus` is a `list of string`, one per menu: `"File: New, Open..., Save|Ctrl+S, -, Quit"` (the title, a colon, the items separated by commas; `-` is a separator line; `Item|Ctrl+S` shows a shortcut and makes Ctrl+S choose the item). Click a title to open its menu, move along the bar to switch menu, Escape or a click elsewhere closes it. Returns the label of the item chosen this frame (by click or shortcut), or `""`. Shortcuts that a focused text field needs for editing (Ctrl+A/C/V/X/Z/Y) stay with the field.
- `gtq.context_menu(x, y, w, h, items)` — a right-click menu for the area: a right click inside it opens the menu at the pointer; returns the chosen label or `""`.
- System dialogs (they wait for the user, and return `""` if cancelled): `gtq.open_file(title, filter)` — a file to open; `gtq.save_file(title, name, filter)` — where to save, suggesting `name`; `gtq.choose_folder(title)`; `gtq.choose_color(current)` — a colour as `"#rrggbb"`. A filter is `""` (any file), `"*.txt *.md"` or `"Images: *.png, *.jpg"`. Choosing a file does not read or write it: that still needs `--allow-read` / `--allow-write`.
- Automatic layout, like a column of tkinter `pack`: `gtq.column(x, y, w, gap)` starts a column; `gtq.row(h)` reserves the next row (`h` high) and returns its y; `gtq.column_x()` / `gtq.column_w()` give the column's x and width. `gtq.form_text(label, value)` and `gtq.form_password(label, value)` put a label and a field on the next row. A complete example is `examples/demos/contacts.gw` (menus, a form, a sortable table, notes, a right-click menu, saving with a dialog, both themes).
- More windows, like tkinter's `Toplevel`: `win = gtq.window(w, h, title)` opens another window and returns its number (the main window, made by `window(...)`, is 1). `gtq.use(win)` makes it the window that drawing and widgets go to, until the next `gtq.use`; `gtq.is_open(win)` tells whether the user has closed it; `gtq.close(win)` closes it. `show()` shows every window at once (only the main one paces the frame rate), each window keeps its own focus, menus and theme, and `open()` is always about the main window.
- Open menus are drawn on top of everything at `show()`, and the widgets under an open menu do not react to the pointer.
- `gtq.password(x, y, w, h, current)` — the same, but shows `•` for each character (and never copies to the clipboard).
- `gtq.submitted()` — `true` on the frame Enter was pressed in a text field (for "press Enter to send").
- `gtq.theme("dark" | "light")` — the colour theme of all the `gtq` widgets (dark by default; the classic ones like buttons, checkboxes and sliders follow it too, while colours you pass yourself stay as given); `gtq.theme_color(name)` gives a theme colour as `"#rrggbb"` for your own drawing (`window`, `field`, `border`, `focus`, `text`, `muted`, `selection`, `accent`, `panel`), e.g. `clear(gtq.theme_color("window"))`.
- `gtq.vslider(x, y, h, value, min, max)` — a vertical slider.
- `gtq.hovered(x, y, w, h)` / `gtq.clicked(x, y, w, h)` — generic hit tests for a region (true on hover / on the click frame).

(`gtq` covers the common Qt Widgets. Qt's other areas are served by other modules: SQL by `db`, networking by `web`/`serve`, processes by `proc`, charts by `chart` — and Globw does not replicate Qt's full class library.)

**`gtq` batch G — 150 more GUI functions.** Four families:

- *Colour helpers* (pure, return a `"#rrggbb"` string or a number): `lighten`,
  `darken`, `mix`, `grayscale`, `invert`, `complement`, `tint`, `shade`,
  `contrast_color`, `from_rgb`, `from_hsl`, `hue_shift`, `saturate`, `desaturate`,
  `with_red`/`with_green`/`with_blue`, `brighten`, `dim`, `mute`,
  `red_of`/`green_of`/`blue_of`, `luminance_of`, `is_dark` (25).
- *Layout helpers* (pure, return a coordinate): `row_x`, `col_y`, `grid_x`,
  `grid_y`, `center_x`, `center_y`, `right_x`, `bottom_y`, `fit_w`, `fit_h`,
  `aspect_w`, `aspect_h`, `lerp_pos`, `remap`, `snap`, `golden`, `pad_in`,
  `inset_w`, `distribute`, `span_end`, `scale_at`, `wrap_index`, `clamp_pos`,
  `cell_x`, `cell_y` (25).
- *Vector icons* `gtq.ic_<name>(x, y, size, color)` — 49 named icons (check, close,
  plus, minus, arrows, chevrons, menu, gear, home, search, heart, star, user,
  bell, mail, trash, pencil, save, folder, file, play, pause, stop, next, prev,
  volume, mute, wifi, battery, lock, unlock, eye, eye_off, calendar, clock, pin,
  tag, flag, bookmark, download, upload, refresh, …) plus the parameterised
  `gtq.icon(x, y, size, "name", color)` (50).
- *More widgets*: display — `card`, `card_header`, `badge`, `chip`, `pill`,
  `avatar`, `status_dot`, `vdivider`, `tooltip`, `toast`, `gauge`, `meter`,
  `spinner`, `titlebar`, `statusbar`, `toolbar`, `breadcrumb`, `kbd`,
  `progress_ring`, `skeleton`, `image_placeholder`, `ribbon`, `note`, `bar`;
  interactive — `icon_button`, `link`, `switch`, `stepper`, `segmented`, `tabs`,
  `numberbox`, `list_item`, `menu_item`, `accordion`, `rating`, `color_swatch`,
  `chip_close`, `fab`, `pagination`, `button_primary`, `button_ghost`, `knob`,
  `scrollbar_v`, `dropdown`, `checkbox_card`, `toggle_icon`, `text_button`,
  `slider_mini`, `stepper_f`, `close_button` (50).

**Rich HTTP client (`net`).** Beyond `web`'s simple get/post, `net` speaks the full
set of methods, custom headers and URL parsing:

- `net.request(method, url, body)` — any method (`"GET"`, `"POST"`, `"PUT"`, `"DELETE"`, `"PATCH"`, …); returns the reply, or fails on a non-2xx status.
- `net.send(method, url, body, header, value)` — the same with one request header set (e.g. an `Authorization` token).
- `net.status(method, url)` — the status code as a number, even for 4xx/5xx (only an unreachable host fails).
- `net.header(url, name)` — a response header from a GET.
- `net.ok(url)` — `true` when a GET returns 2xx.
- `net.host(url)`, `net.path(url)`, `net.query(url, key)` — parse a URL (no request made).

**Unicode-aware text (`unicode`).** `unicode.upper`/`unicode.lower` (full Unicode
case, so `straße` → `STRASSE`), `unicode.reverse`, `unicode.trim`, and the
single-character tests `unicode.is_letter`, `unicode.is_digit`, `unicode.is_space`,
`unicode.is_upper`.

**`grad` — automatic differentiation.** A built-in reverse-mode autodiff engine: build
an expression from `grad.var(x)` / `grad.const(x)` and the ops `add`, `sub`, `mul`, `div`,
`neg`, `pow`, `exp`, `ln`, `sin`, `cos`, `tanh`, `sigmoid`, `relu` (each returns a node
handle), then `grad.backward(node)` fills every input's gradient, read with `grad.grad(h)`
(and the value with `grad.value(h)`); `grad.reset()` starts a new tape. Gradient descent
is a few lines — e.g. minimising `(x-5)^2` converges `x` to 5. A language with
differentiable values built in is something Python needs PyTorch/JAX for.

**`task` — cooperative tasks (green threads).** `task.spawn(f)` starts the function
`f` as a lightweight task and returns its handle; `task.yield()` hands control to the
next ready task; the program ends when every task has finished. Tasks share everything
(globals, the window, files) and run one at a time on a single thread — switching only at
`task.yield()` — so there are no data races. `task.await(handle)` blocks the current task until that task has finished (a join);
`task.done(handle)` tests it without blocking. `task.id()` is the running task's handle
and `task.count()` the number of tasks. (A worker is usually a no-argument lambda:
`w = function()` … `end procedure`, then `h = task.spawn(w)` … `task.await(h)`.) Workers
talk to each other through **channels**: `task.channel()` makes one and returns its
handle, `task.send(ch, text)` puts a text value on it, and `task.recv(ch)` takes the next
one — **blocking** the task if the channel is empty until another task sends (so a
producer and a consumer task hand work back and forth). `task.has(ch)` checks for a
waiting value without blocking. Channels carry text, so send numbers with `to_text` and
read them back with `to_float` / `to_int`.

**Work on every core: `task.map`.** The tasks above take turns on one core. For
work that can be split, `task.map(f, items)` runs the function `f` on every element
of the list `items` on all the cores at once, and returns the list of results in the
same order:

```
import task
variables:
    blocks, counts as list of int
function primes_in(k as int) as int
    ' ... a long computation on block k ...
end
blocks = [0, 1, 2, 3, 4, 5, 6, 7]
counts = task.map(primes_in, blocks)
```

- `f` takes one number, text or bool and gives back one; `items` is a list of
  values of that type.
- Each core runs its own copy of the program, so nothing is shared and nothing can
  clash: `f` sees the simple global variables (numbers, texts, bools) as they were
  at the call, and its changes to them stay in its copy. Lists, dictionaries and
  objects of the program are not visible to it, and neither are windows or the
  state of modules like `pylib`.
- What `f` prints comes out in the order of the list, after the call.
- An error in `f` stops the call and names the element: `task.map: element 70: ...`.
- `task.workers(n)` sets how many cores it uses (`0`, the default, means all of
  them). The threads are kept from one call to the next.
- With `import jit` each copy compiles its hot code too.

**`ai` — chat with a language model.** One module for both paid API keys and local
models, because Groq, OpenRouter, OpenAI and a local **Ollama** all speak the same
`POST {endpoint}/chat/completions` API. Pick a backend with `ai.use_groq(key, model)`,
`ai.use_openrouter(key, model)`, `ai.use_openai(key, model)` or `ai.use_ollama(model)`
(local, no key), or set `ai.endpoint`, `ai.key`, `ai.model` by hand; `ai.system(text)`
sets a system prompt and `ai.temperature(t)` the randomness. Then `ai.ask(prompt)`
returns a one-shot answer, while `ai.say(prompt)` keeps the conversation (it remembers
the previous turns) and `ai.reset()` clears that history. Example (fully local): 
`ai.use_ollama("llama3")` then `ai.ask("Capital of Italy?")`.
Sampling and limits: `ai.max_tokens(n)`, `ai.top_p(p)`, `ai.seed(n)`, `ai.stop(text)`
and `ai.timeout(seconds)`. Build a conversation by hand with `ai.add_system(text)`,
`ai.add_user(text)` and `ai.add_assistant(text)`; read it back with `ai.history()`,
get the previous answer with `ai.last()` and the tokens it cost with `ai.tokens()`.
`ai.json(prompt)` forces the reply to be a JSON object (returns its text). `ai.embed(text)`
returns the text's embedding as a **nungw** vector — so you can rank by similarity with
the array engine. `ai.models()` lists the model names the endpoint offers.

**`symbol` — symbolic mathematics.** Build an expression tree from `symbol.var("x")`,
`symbol.const(c)` and the ops `add`, `sub`, `mul`, `div`, `pow`, `neg`, `sin`, `cos`,
`exp`, `ln` (each returns a node handle); then `symbol.diff(expr, var)` returns the
symbolic derivative, `symbol.simplify(expr)` folds constants and trivial identities
(`x+0`, `x*1`, `x*0`, `x^1`, …), `symbol.eval(expr, var, value)` substitutes and
evaluates, and `symbol.text(expr)` prints it. `symbol.reset()` clears the tape. The
simplifier is basic — it keeps results correct, not fully canonical — so a derivative may
read e.g. `(x^3)*(3*(1/x))` rather than `3*x^2`, but evaluates identically.

**`synth` — audio synthesis and DSP.** Make and shape sound buffers: `synth.rate(hz)`
sets the sample rate; `synth.tone(freq, seconds, wave)` generates `"sine"`, `"square"`,
`"saw"`, `"triangle"` or `"noise"`; `synth.buffer`/`synth.silence` make empty ones. Shape
them in place (each returns the handle, for chaining): `gain`, `mix`, `concat`, `fade`
(attack/release), `lowpass`, `highpass`, `normalize`. Measure with `length`, `duration`,
`peak`, `rms`, and `dominant` (the fundamental frequency, via a DFT). Save and load 16-bit
WAV with `save_wav` / `load_wav`, and `synth.play(path)` hands a file to the OS player.

**`gwsim` — 2D physics.** A little world of circular bodies: `gwsim.body(x, y, r, mass)`
→ handle, `gwsim.fix(h, true)` makes it static, `gwsim.gravity(gx, gy)` and
`gwsim.bounds(x, y, w, h, restitution)` set the world; `gwsim.push`, `gwsim.set_vel`,
`gwsim.set_pos` drive a body; `gwsim.step(dt)` integrates everything and resolves
wall and body-body collisions with impulses; read state with `gwsim.x`/`y`/`vx`/`vy`,
test contact with `gwsim.collide(a, b)`, count with `gwsim.count`, clear with
`gwsim.reset`. Draw each body yourself with `circle(gwsim.x(h), gwsim.y(h), r, color)`.

**`gwframe` — numeric dataframe (pandas-like).** Load a numeric CSV with a header into
a frame: `gwframe.from_csv(path)` → handle. Inspect with `rows`, `cols`, `colname(f, i)`,
`get(f, row, name)`; aggregate a column with `sum`, `mean`, `min`, `max`, `std`; reshape
with `filter(f, name, op, value)` (op is `">"`, `"<"`, `">="`, `"<="`, `"=="`, `"!="`),
`sort(f, name, ascending)`, `head(f, n)`, and `group_sum` / `group_mean(f, keyCol, valCol)`;
output with `show(f, n)` (a printable table) and `to_csv(f, path)`. `gwframe.free(f)`
releases it.

**`gwgame` — 2D game toolkit.** Primitives for little games, on top of the graphics
window: collisions `aabb`, `hit_circle`, `point_in`, `overlap`; input `axis(negKey, posKey)`
(returns -1/0/1) and `key`; movement `move_toward`, `wrap` (screen wrap), `bounce`
(reflect a velocity at a wall), `clampf`, `lerp`, `snap`, `cell`; vectors `distance`,
`direction`, `vx`/`vy` (velocity from speed and angle), `angle_diff`, `reached`, `sign`;
and drawing `sprite(x,y,w,h,color)` and `tile(x,y,size,color)`. A paddle-and-ball game
fits in ~25 lines, in one binary with no dependencies.

**Constant folding.** A sub-expression made only of number literals and `+`, `-`, `*`
is computed once at compile time, so `(5 + 2) * (5 - 4)` becomes the literal `7` and
costs nothing at run time — even inside a loop. Integer overflow is still reported at
run time, so the result is always identical to evaluating it. (Independent *cheap*
operations are not worth spreading over CPU cores — a single core already runs them in
parallel on its several arithmetic units; real multi-core speed-ups come from heavy
independent work, which `nungw` arrays do with threads and `proc` does with processes.)

**Where `import` looks for a module.** A module `foo` is loaded from `foo.gw`, searched
in this order: next to the file that imports it, then the main program's folder, then a
`libs/` folder there, then every directory listed in the `GLOBW_PATH` environment
variable (a minimal package path, OS path separator). Built-in modules need no file.

**Getting a module from the web.** `globw add <url>` downloads a `.gw` file and saves it
into a `libs/` folder in the current directory, so `import` can then find it — a minimal
way to share modules. The module name comes from the file name in the URL
(`https://.../shapes.gw` → `import shapes`).

### 6.13 Classes

A class groups data (fields) and the operations on it (methods). Objects are made with `new`.

```
variables:
    p as Point
    path as list of Point

class Point
    variables:
        x, y as float

    procedure new(x as float, y as float)      ' the constructor
        self.x = x
        self.y = y
    end procedure

    function distance(other as Point) as float
        return sqrt((self.x - other.x) * (self.x - other.x) + (self.y - other.y) * (self.y - other.y))
    end function

    procedure move(dx as float, dy as float)
        self.x = self.x + dx
        self.y = self.y + dy
    end procedure
end class

p = new Point(3, 4)
output(p.x, " ", p.distance(new Point(0, 0)))
p.move(1, -1)
append(path, new Point(0, 0))
output(path[1].x)
```

- **Definition:** `class Name ... end class`, at the top level like functions, after the main `variables:` block. Fields go in one or more `variables:` blocks; methods are `function`/`procedure` definitions. A class can be used before it is defined. (For now classes are defined only in the main program, not in imported modules.)
- **Type:** a class name is a type, so a variable, parameter, field or return value can be an object: `p as Point`, `) as Point`, `list of Point`, `dict of string to Point`. Fields cannot be fixed arrays or matrices (use a list).
- **`self`** is the current object inside a method; `self.field` and `self.method(...)` reach its own fields and methods. `self` is reserved.
- **Constructor:** the method `new`, a procedure, run by `new Class(args)`. Without a constructor, `new Class()` takes no values. Every object starts with its number fields at 0, bool fields `false`, string fields `""`, list and dictionary fields empty, and object fields with no value yet.
- **First values of fields:** a field can be declared with a value, as a variable can: `legs as int = 4`, `x, y as float = 0`, `tags as list of string = ["new"]`. Every new object gets these values before its constructor runs (the parent class's fields first), so the constructor already sees them; with no constructor at all, `new Class()` gives them too. Each object gets a list of its own.
- **Objects are references,** like lists and dictionaries: `b = a` makes `b` another name for the same object, and passing an object to a function lets it change the object. They can go in lists, dictionaries and other objects.
- **Fields and methods:** `object.field` reads or assigns a field; `object.method(args)` calls a method. These work on any object expression, like `line[i].x` or `line[i].move(1, 0)`.
- **Printing:** `output(p)` prints an object as `Point(x=3.0, y=4.0)`.
- **Inheritance:** `class Child is Parent` makes `Child` inherit the fields and methods of `Parent` (single inheritance). A `Child` object can be used wherever a `Parent` is expected (variable, parameter, list element). `Child` can **override** a method by redefining it with the same parameters and return type; the version that runs is chosen by the object's real class (dynamic dispatch), even through an inherited method that calls `self.method(...)`.
- **`parent`** inside a method calls the parent class's version: `parent.new(...)` in a constructor, `parent.area()` in an overridden method. The constructor `new` may take different parameters from the parent's.
- **`object is Class`** is `true` when the object's class is `Class` or a subclass of it.
- **Errors:** an unknown class, a field or method a class does not have, the wrong number of constructor or method values, assigning the wrong type to a field, a field or variable named `self`, a duplicate class, field or method, or a constructor written as a function, an unknown parent, an inheritance cycle, or an override whose parameters or return type differ.

### 6.14 Error handling

A run-time error normally stops the program. A `try` block catches it instead.

```
variables:
    problem as string
    n as int

n = 0
try
    output(100 div n)
catch problem                ' "problem" receives the error message
    output("Something went wrong: ", problem)
always                       ' optional: runs on every path
    output("Done.")
end try

fail "the balance cannot be negative"   ' raise your own error
```

- **`try ... catch name ... [always ...] end try`**: the `try` body runs; on a run-time error control jumps to the **`catch`** block, with the message stored in `name` (a declared `string` variable). The **`always`** block, if present, runs afterwards on both paths (no error and caught error).
- Caught errors include every run-time error: division by zero, a value that cannot be read by `input`, a missing file, an index or key out of range, and `fail`.
- **`fail message`** raises a run-time error on purpose, with a text message.
- An error raised inside a called function, and not caught there, unwinds to the nearest `try` in the caller.
- If no `try` catches it, the program stops with the error, as before.
- Leaving a `try` with `return`, `break` or `continue` removes its handler correctly.
- Note: if the `catch` block itself raises an error, the `always` block is skipped and the error propagates outward.

### 6.15 Functions as values

A function can be stored in a variable, passed to another function, and called
through the variable. There are also short anonymous functions (lambdas).

```
variables:
    op as function(int, int) as int     ' a function type
    double, noisy as function(int) as int

function plus(a as int, b as int) as int
    return a + b
end function

op = plus                               ' a named function used as a value
output(op(3, 4))                         ' called through the variable

' a lambda: one line with "gives", or a block closed by end function
double = function(x as int) as int gives x * 2
noisy = function(x as int) as int
    output("seen ", x)
    return x
end function
```

- **Function type:** `function(T1, T2) as R` (or `function(T1, T2)` for a value
  that returns nothing). It can be the type of a variable, parameter, field,
  list element or dictionary value.
- A **named function** used where a value is expected becomes a function value.
  Calling it through a variable passes all its parameters (no defaults or names).
- A **lambda** is `function(params) as R gives expression` (one line) or the
  block form `function(params) as R ... end function`. A lambda is a value.
- **Limit (for now):** a lambda does not capture the variables around it — it
  uses only its own parameters, globals and other functions. (Planned next.)

**List operations** that take a function:

| Command | Result | Effect |
|---|---|---|
| `transform(list, f)` | `list of R` | a new list with `f` applied to each element (map) |
| `keep(list, f)` | same list type | a new list with the elements where `f` is true (filter) |
| `reduce(list, f, start)` | the accumulator type | folds the list to one value: `f(acc, element)` |

```
squares = transform(nums, function(x as int) as int gives x * x)
odds    = keep(nums, function(x as int) as bool gives x mod 2 == 1)
total   = reduce(nums, function(acc as int, x as int) as int gives acc + x, 0)
```

### 6.16 Tuples

A tuple groups a fixed number of values that may have different types, without
defining a class. Its main use is returning several values at once.

```
variables:
    point as tuple of (int, int)
    lo, hi as int

point = (3, 7)                 ' a tuple literal (two or more values)
output(point.1, " ", point.2)  ' elements by 1-based position

function range(l as list of int) as tuple of (int, int)
    return (minimum(l), maximum(l))
end function

lo, hi = range([5, 2, 9])      ' unpacking: several variables from one tuple
lo, hi = (hi, lo)              ' the right side is evaluated first, so this swaps
```

- **Type:** `tuple of (T1, T2, ...)`, two or more element types (any type).
- **Literal:** `(a, b, ...)` with at least one comma. `(x)` alone is just grouping.
- **Access:** `t.1`, `t.2`, ... by 1-based position (checked at compile time).
- **Unpacking:** `a, b = t` assigns the elements to the variables, which must be
  declared and match the element types; the counts must be equal. `_` skips a
  part (`a, _ = t`), a nested tuple unpacks with parentheses (`a, (b, c) = t`),
  and the right side needs no parentheses (`a, b = b, a` swaps). An `int` part
  stored into a `float` variable becomes a `float`.
- **In loops:** `for(name, age in people)` unpacks each tuple of a list, and
  `for(k, v in d)` gives each key of a dictionary with its value; `_` and nested
  tuples work there too (`for(name, _ in people)`).
- A tuple is printed like a list (`[3, 7]`).

### 6.17 Enums

An enum is a type with a fixed set of named values — a state, a direction, a
level — so a variable can hold only one of them, and a typo is a compile-time
error instead of a wrong string at run time.

```
enum Light red, yellow, green      ' on one line

enum Level                         ' or as a block, with commas or one per line
    low, medium
    high
end enum

variables:
    l as Light
    lv as Level

l = Light.red                      ' a value: EnumName.value
match l
    when Light.red
        output("stop")
    when Light.yellow to Light.green
        output("go, carefully")
end match
output(l)                          ' red
for(lv in Level.values)            ' every value, in order
    output(lv)
end loop
```

- **Declaration:** `enum Name a, b, c` on one line, or `enum Name` … `end enum`
  with the values separated by commas or newlines. Enums go before or after the
  `variables:` block, in the main program (not in an imported module, for now).
  Each enum needs at least one value; names cannot repeat.
- **Type:** the enum name is a type like `int` or a class: variables, parameters,
  return values, class fields, `list of Level`, `dict of string to Level` and
  tuples can hold enum values. A value of another enum, or an `int`, does not fit.
- **Values:** `Name.value`; `Name.values` is the list of all values in order.
- **Comparing:** `==` and `!=`, and `<`, `<=`, `>`, `>=` by the order of the
  declaration (`Level.low < Level.high`), so `match` ranges like
  `when Level.low to Level.medium` work. Only values of the same enum compare;
  enum values do no arithmetic.
- **As text:** `output`, `+` with a string, `${value}`, `to_text` and `format`
  show the value's name (`medium`), and lists and dictionaries of enum values
  show names too (`[low, medium, high]`).

### 6.18 Permissions (running untrusted code)

A program's access to the system is **denied by default**. The `gw` command grants
each kind of access only when you ask for it, so running a `.gw` file you did not
write — or a library installed with `gwget` — cannot touch your shell, network or
files unless you allow it.

```
gw program.gw                            ' no shell, no network, no files
gw --allow-net program.gw                ' network allowed
gw --allow-read --allow-write program.gw ' read and write files
gw --allow-all program.gw                ' everything (use with care)
```

A flag can be **scoped** with `=`: `--allow-net=api.example.com` permits only that
host (comma-separate several, e.g. `--allow-net=a.com,b.com`), and
`--allow-read=./data` / `--allow-write=./out` permit only paths under those
directories. A bare flag (no `=`) grants the whole category.

| Flag | Permits |
|---|---|
| `--allow-run` | `shell.run`, the `proc` module, the `ffi` module (native code) and the `pylib` module (Python) |
| `--allow-net` | the `web`, `serve` and `net` modules, and `ai` requests |
| `--allow-read` | reading files, and `db.open` / `db.value` / `db.query` |
| `--allow-write` | `write_file`, the `chart` module, and `db.run` |
| `--allow-all` | all of the above |

Without the matching flag the call fails with a clear error that names the flag to
add. Pure computation — maths, strings, collections, `nungw`, graphics windows —
needs no permission.

### 6.19 Foreign functions (`ffi`)

`import ffi` calls C functions from a native shared library, so Globw can reach
anything with a C ABI. It runs native code, so it needs `--allow-run`. The FFI is
**cross-platform** (it loads `.dll`, `.so` or `.dylib` and uses the platform's C
calling convention); only the library *name* differs per OS — e.g. `"msvcrt.dll"`
on Windows, `"libm.so.6"` / `"libc.so.6"` on Linux, `"libSystem.dylib"` on macOS.

```
import ffi
variables:
    m as int
m = ffi.open("msvcrt.dll")            ' a .dll / .so / .dylib; returns a handle
output(ffi.real(m, "sqrt", [2.0]))    ' double sqrt(double)  -> 1.4142135623730951
output(ffi.real(m, "pow", [2.0, 10.0])) ' double pow(double,double) -> 1024.0
output(ffi.int(m, "abs", [-9]))        ' int abs(int)         -> 9
```

- `ffi.open(path)` loads the library and returns an integer handle.
- `ffi.int(handle, name, args)` calls a function whose arguments are all 64-bit
  integers **or pointers** (a pointer is just an address, i.e. an integer) and
  returns a 64-bit integer or pointer; `ffi.int32(...)` is the same for a C `int`
  (32-bit) return; `ffi.real(...)` is for `double` arguments and return.
- `ffi.cstr(s)` copies a Globw string into a C string and returns its pointer (to
  pass as a `char*`); `ffi.read(ptr)` reads a C string at a pointer back into a
  Globw string; `ffi.buffer(g)` returns the address of a nungw's data, so a C
  function can read or write the array in place.
- For **C structs and out-parameters** (most C APIs take a *pointer* to a struct):
  `ffi.alloc(n)` reserves `n` zeroed bytes and returns the address;
  `ffi.poke_int` / `ffi.poke_i32` / `ffi.poke_real(ptr, offset, value)` write a
  field; `ffi.peek_int` / `ffi.peek_i32` / `ffi.peek_real(ptr, offset)` read one.
  So you build a struct field by field, pass its pointer, and read fields back.

```
m = ffi.open("msvcrt.dll")
output(ffi.read(ffi.int(m, "getenv", [ffi.cstr("PATH")])))   ' char* getenv(char*)
output(ffi.int32(m, "atoi", [ffi.cstr("-42")]))              ' int atoi(char*) -> -42
a = nungw.of([1.0, 2.0, 3.0])
n = ffi.int(m, "memset", [ffi.buffer(a), 0, 24])             ' zero the array in place
```

- Up to six arguments, and a single call cannot mix integer and floating-point
  arguments. For anything more general, build with `--features ffi-full` (which
  compiles the C **libffi**): `ffi.call_int(lib, name, sig, args)` and
  `ffi.call_real(...)` take a signature string — one character per argument,
  `i` int64, `d` double, `f` float32, `p` pointer — and call **any** C signature,
  mixing integers and floats freely:

  ```
  ffi.call_real(m, "ldexp", "di", [1.5, 3.0])   ' double ldexp(double, int) -> 12.0
  ```

  The plain build stays pure-Rust (no libffi, single binary) and reports a clear
  error if `ffi.call_*` is used without the feature. Structs and callbacks are
  out of scope either way; the signature is assumed to match, as with any FFI.

### 6.20 Python's libraries (`pylib`)

`pylib` is a way out to Python's libraries for the times Globw has no library of
its own for a job: `import pylib`, then import a Python module and call it. It is
not how Globw is meant to be written; the built-in modules come first.

`pylib` uses the Python already installed on the computer; nothing of Python is
inside `gw`. The first `pylib` call finds it: `GLOBW_PYTHON` (the path of a
`python` executable) when it is set, else `python`, `py -3` and `python3` on
Windows, `python3` and `python` elsewhere: the first whose library loads. Its
module search path comes along, so a virtual environment's packages are found
too. Starting Python adds about 0.1 s, once.

Python code can read and write files, use the network and run commands, out of
reach of Globw's permissions, so **every `pylib` function needs `--allow-run`**.

A Python object stays in Python; the program holds it as an `int` handle (like a
`db` connection). Plain Globw values passed to `pylib.call`, `pylib.method` and
`pylib.value` become Python objects: `int`, `float`, `string`, `bool`, lists and
arrays (Python lists), dictionaries (dicts), sets, and `nungw` arrays (NumPy
arrays, with their shape; NumPy must be installed). Objects and functions stay in
Globw. The `pylib.to_...` functions bring a result back.

**A Python module by name.** `import pylib.random` makes the Python module
`random` usable with a dot, as in Python, and its results become the type of the
place that takes them:

```
import pylib.random
import pylib.math as pymath
variables:
    secret as int
    r as float
secret = random.randint(1, 100)    ' an int, because secret is an int
r = pymath.sqrt(2)                 ' a float
output(pymath.pi)                  ' shown as text
random.seed(4)                     ' on its own line: the result is let go
```

- The name is the module's last part (`import pylib.os.path` gives `path`), or the one after `as`.
- A name that is already a Globw module (`math`, `text`…) must be renamed: `import pylib.math as pymath`.
- The result is converted where its type is known: assigned to a variable or an element (`int`, `float`, `string`, `bool`, `list of int/float/string`, `nungw`), given to `output`, or returned from a function. Anywhere else (inside `+`, as an argument of a Globw function) is an error before running: put it in a variable first, or convert it with `pylib.to_int(...)` and the other `pylib.to_...`.
- If Python gives a value that does not fit (a text where an `int` is expected) it is a run-time error.
- Inside the other `pylib` functions it stays a handle: `pylib.method(random.Random(5), "random")`.
- `pymath.pi` without brackets reads a value of the module.
- Every call needs `--allow-run`, as the rest of `pylib`.

```
import pylib
variables:
    np, a as int
    g as nungw of float
np = pylib.module("numpy")
a = pylib.method(np, "linspace", 0.0, 1.0, 5)   ' numpy.linspace(0.0, 1.0, 5)
g = pylib.to_nungw(a)                           ' nungw[0.0, 0.25, 0.5, 0.75, 1.0]
output(pylib.to_float(pylib.method(a, "mean"))) ' 0.5
```

| Function | Result | What it does |
|---|---|---|
| `pylib.module(name)` | `int` | imports a Python module (`"numpy"`, `"os.path"`) |
| `pylib.call(f, values...)` | `int` | calls `f` with Globw values, turned into Python objects |
| `pylib.method(o, name, values...)` | `int` | calls the method `name` of `o` the same way |
| `pylib.call_with(f, handles)` | `int` | calls `f` with Python objects the program already holds (a list of handles) |
| `pylib.method_with(o, name, handles)` | `int` | the same for a method |
| `pylib.get(o, name)` | `int` | the attribute `o.name` |
| `pylib.set(o, name, h)` | — | sets `o.name` to the object `h` |
| `pylib.item(o, k)` | `int` | `o[k]`: a position counted from 1 for a sequence, or a key for a dictionary |
| `pylib.len(o)` | `int` | `len(o)` |
| `pylib.value(v)` | `int` | a Globw value as a Python object |
| `pylib.eval(expr)` | `int` | the value of a Python expression |
| `pylib.run(code)` | — | runs Python statements (definitions, imports) |
| `pylib.share(name, h)` | — | makes the object `h` a variable `name` for `pylib.eval` and `pylib.run` |
| `pylib.to_int(h)`, `pylib.to_float(h)`, `pylib.to_text(h)`, `pylib.to_bool(h)` | `int`, `float`, `string`, `bool` | the object as a Globw value (`to_text` is Python's `str`, `to_bool` its truth) |
| `pylib.to_ints(h)`, `pylib.to_floats(h)`, `pylib.to_texts(h)` | a list | the items of any Python iterable |
| `pylib.to_nungw(h)` | `nungw of float` | any array-like object (a NumPy array, nested lists) as a `nungw` array |
| `pylib.is_none(h)` | `bool` | whether the object is `None` |
| `pylib.free(h)` | — | lets go of the object (handles are kept until freed or the program ends) |
| `pylib.version()` | `string` | the Python version in use, e.g. `"3.14.10"` |

- `pylib.eval`, `pylib.run` and `pylib.share` share one namespace, so a function
  defined with `pylib.run` can be called later with `pylib.eval("name")`.
- A Python exception becomes a run-time error that `try` can catch:
  `Python raised ZeroDivisionError: division by zero`. A missing module also
  says how to install it (`python -m pip install ...`).
- Python's `print` and Globw's `output` appear in the order they ran.
- Values **by name** (Python's keyword arguments) are written as in a Globw call,
  after the others: `random.sample(xs, k = 3)`,
  `pylib.method(df, "to_csv", "out.csv", index = false)`,
  `pylib.call(f, 2.567, ndigits = 1)`. A name given twice is an error before
  running; a name the Python function does not take is Python's `TypeError`.
- Each call crosses from Globw to Python and back: fine for calling a library,
  slow inside a loop of millions of turns. Work that runs in Python runs at
  Python's speed, on one core.

## 7. Stability (from Globw 1.0)

- A program written for a 1.x version runs on every later 1.y version, with the
  same results.
- Something that has to change is first announced with a **warning** for at least
  one version, and `gw fix` rewrites it (as it does for the standard-library names
  that moved in 0.1.8).
- New built-in functions go into **modules** (`text.…`, `units.…`), never among the
  names without a module, so they cannot clash with the names of a program. A
  program may reuse a built-in name anyway (§3).
- Both ways of closing a block stay valid: a plain `end` and the long forms
  (`end if`, `end loop`, `end function`…).
- The order of a program stays fixed: `global variables:`, `variables:`, classes,
  functions and procedures, then the statements.

## 8. Errors

There is one format for all errors, with line, column and a marker under the offending code:
```
Error at line 7, column 5: variable "total" is not declared
    total = 0
    ^^^^^
Hint: add it to "variables:" at the top of the program
```
- **Before running**: syntax, names, types, value before use, missing `return`, and programs nested more than 80 levels deep or with a statement of more than 1000 operations.
  - The lexer and the parser stop at the first error.
  - The checker reports every error it finds, up to 20, sorted by position.
  - The program does not start.
- **While running**: index out of range, division by zero, overflow, invalid input, unassigned element or global, `step 0`, runaway recursion (more than 100,000 nested calls).
  - The program stops with the same format, pointing at the code being executed.
  - When the error happens inside a function call, a **call stack** is printed
    after the hint, with each function's parameters and their values ("Call stack
    (most recent first): in inner(x=0) at line 2, called from outer(n=0) at line
    5, …"), so you see how the program got there and with which arguments.
- **Exit codes**: 0 = ok, 1 = error before running, 2 = error while running, 3 = usage error (missing file etc.).

## 9. Architecture

```
source.gw → Lexer → Parser → Checker → Compiler → VM
            tokens    AST    typed IR   bytecode
```

The project is a Cargo project at the repository root, with one module per phase:

| Module | Job | Depends on |
|---|---|---|
| `errors.rs` | `Pos`, `Error` (position, message, hint) and rendering | — |
| `lexer.rs` | text → tokens with line/column | errors |
| `ast.rs` | syntax tree | errors |
| `parser.rs` | tokens → AST; block matching (`end if`, `end loop`…) | lexer, ast, errors |
| `tir.rs` | typed IR: types, places, typed expressions/statements | ast, errors |
| `checker/` | names and scopes, type checking, definite assignment, return paths → typed IR | ast, tir, errors |
| `bytecode.rs` | instruction set and module layout | tir, errors |
| `compiler.rs` | typed IR → register bytecode | tir, bytecode |
| `vm.rs` | bytecode execution | bytecode, errors |
| `lib.rs` | `compile` and `run` entry points | all |
| `builtins.rs` | table of built-in procedures/functions (names, parameter and return types) and their run-time dispatch | tir, canvas, graphics, dialogs |
| `canvas.rs` | pixel buffer: colors, shapes, text (no window, testable) | — |
| `graphics.rs` | the window, keyboard and mouse (crate `minifb`) | canvas, render3d |
| `render3d.rs` | 3D camera, shapes, clipping, shading and depth buffer on a canvas | canvas |
| `dialogs.rs` | cross-platform message, Yes/No and input boxes (crate `tinyfiledialogs`) | — |
| `main.rs` | command line | lib |

**Speed choices**
- **Register-based** bytecode, like Lua 5: fewer instructions than a stack machine.
- **Type-specialized instructions** (`AddI`, `AddR`, `CmpI`…): the types are already known, so the VM never checks them during operations.
- Integers and reals are never heap-allocated. Strings, arrays and lists are shared by reference.
- Globals live in fixed-index slots and are never looked up by name at run time.

**Saving the window.** `screenshot("file.png")` saves what the graphics window shows as a PNG image (it needs `--allow-write`, like any file written).

**Testing.** A test is a procedure whose name starts with `test_` and takes no parameters, in a file whose name ends in `_test.gw` or starts with `test_`. Inside it, `expect(condition)` checks that a condition holds, and `expect_equal(got, wanted)` that two values are equal (numbers by value, so `3` equals `3.0`; text, lists and dictionaries as they print). `gw test` finds the test files in the current folder and the ones below it (or in the files and folders named after it) and runs every test on its own: a fresh run of the file, its main part first (the place to set things up), then the test. A failed expectation, or any run-time error, fails the test with its line and the two values; what a failing test printed is shown under it.

```
' math_test.gw
function half(x as int) as int
    return x div 2
end function

procedure test_half()
    expect_equal(half(8), 4)
    expect(half(1) == 0)
end procedure
```

```
$ gw test
math_test.gw
  ok    test_half

1 passed, 0 failed (0.01 s)
```

`gw test` ends with status 1 when a test fails, so it can stop a CI job. Tests get no permissions unless given: `gw test --allow-read`.

**Command line** (the binary is `gw`)
```
gw program.gw            run the program
gw --repl                start an interactive REPL (declarations, assignments and
                         function/class definitions persist across lines, a bare
                         expression prints its value, and multi-line blocks such as
                         for/if/function are read until their matching end)
gw --version             print the version (gwget --version too)
gw test [paths]          run the tests (procedures test_... in *_test.gw and test_*.gw
                         files), each on its own; status 1 if one fails
gw fmt program.gw        re-indent the file in place (four spaces per block level);
                         with no file, format standard input to standard output
gw fix program.gw        rewrite the old standard-library names (before 0.1.8)
                         with the new ones, in place; with no file, standard
                         input to standard output
gw --check program.gw    type-check only, do not run (prints "No errors found.")
gw --json program.gw     report errors as a JSON array (for editors / CI),
                         e.g. gw --check --json x.gw -> [] or [{"line":3,"col":5,
                         "len":7,"message":"...","hint":null,"file":"x.gw"}]
gw --profile program.gw  run and show where the time goes, on stderr: each
                         function's calls (exact), its own time and its time
                         with the functions it calls, then the slowest source
                         lines. It samples every 0.1 ms, so a short run gives
                         rough times; it measures the interpreter (no JIT)
gw --trace program.gw    run, printing each executed source line to stderr
                         (indented by call depth) — a simple step trace
gw --dap                 the debugger for editors: speaks the Debug Adapter
                         Protocol on stdin/stdout (breakpoints, step over/into/
                         out, pause, the call stack, the variables of each frame
                         and the globals, and a stop on any uncaught run-time
                         error). VS Code starts it through the Globw extension.
gw --builtins            print every built-in's name and signature as JSON (editors)
gw --symbols program.gw  print the file's definitions as JSON (editor outline / go-to)
```

## 10. Tests

- **Unit tests** for every module.
- **Examples**: the `examples/` folder holds pairs of `name.gw` + `name.expected` (expected output) and, where needed, `name.input`. One test runs them all and compares the output. Examples that *must* fail are included too, with their expected error text.
- **Benchmarks** (`bench/`, described in `bench/README.md`): twelve tests (recursive Fibonacci, a counting loop, Mandelbrot, a sieve, four array kernels, strings, hash maps, sorting and object allocation) written in Globw, Python, C++, Go and Java. `bench/full.py` runs them 15 times each, interleaved in random order, on every core or pinned to one (`--single`), and reports the median and interquartile range, the start-up of each language apart, the peak memory and the lines of code; every output is checked against a value worked out independently (`bench/expected.py`), and every run is kept in `bench/results/*.csv`.
  **Targets**: the interpreter ahead of Java's bytecode interpreter (`java -Xint`) on plain code; with `import jit`, level with C++ and Go on numeric loops.
