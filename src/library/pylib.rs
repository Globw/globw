//! The "pylib" module: a way out to Python's libraries. It loads the Python that
//! is installed on the computer (never a copy inside `gw`), the first time a
//! program uses the module, and lets the program import Python modules, call
//! them and turn their results back into Globw values.
//!
//! Python objects live on the Python side; Globw holds them as int handles
//! (like a `db` connection). Plain Globw values (numbers, strings, bools, lists,
//! dictionaries, sets, `nungw` arrays) are turned into Python objects when they
//! are passed, and back with the `pylib.to_...` functions.
//!
//! Python code can read and write files, open the network and run commands, out
//! of reach of Globw's permissions, so every function needs `--allow-run`.
//!
//! Finding Python: `GLOBW_PYTHON` (the path of a python executable), else
//! `python3`, `python` and on Windows the `py` launcher, in that order. That
//! Python is asked where it lives, which shared library it uses and its module
//! search path (so a virtual environment's packages are found too).
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_long, c_void, CStr, CString};
use std::rc::Rc;
use std::sync::OnceLock;

use crate::vm::Value;

type P = *mut c_void;

const FILE_INPUT: c_int = 257;
const EVAL_INPUT: c_int = 258;

/// The C functions of the Python library that pylib uses: all are in Python's
/// stable ABI, so any CPython 3.8 or later works.
struct Api {
    _lib: libloading::Library,
    gil_ensure: unsafe extern "C" fn() -> c_int,
    gil_release: unsafe extern "C" fn(c_int),
    version: unsafe extern "C" fn() -> *const c_char,
    import: unsafe extern "C" fn(*const c_char) -> P,
    run_string: unsafe extern "C" fn(*const c_char, c_int, P, P, *mut c_void) -> P,
    get_attr: unsafe extern "C" fn(P, *const c_char) -> P,
    set_attr: unsafe extern "C" fn(P, *const c_char, P) -> c_int,
    has_attr: unsafe extern "C" fn(P, *const c_char) -> c_int,
    call: unsafe extern "C" fn(P, P, P) -> P,
    str_of: unsafe extern "C" fn(P) -> P,
    is_true: unsafe extern "C" fn(P) -> c_int,
    size: unsafe extern "C" fn(P) -> isize,
    get_item: unsafe extern "C" fn(P, P) -> P,
    get_iter: unsafe extern "C" fn(P) -> P,
    iter_next: unsafe extern "C" fn(P) -> P,
    seq_check: unsafe extern "C" fn(P) -> c_int,
    seq_item: unsafe extern "C" fn(P, isize) -> P,
    tuple_new: unsafe extern "C" fn(isize) -> P,
    tuple_set: unsafe extern "C" fn(P, isize, P) -> c_int,
    list_new: unsafe extern "C" fn(isize) -> P,
    list_set: unsafe extern "C" fn(P, isize, P) -> c_int,
    dict_new: unsafe extern "C" fn() -> P,
    dict_set: unsafe extern "C" fn(P, P, P) -> c_int,
    dict_set_str: unsafe extern "C" fn(P, *const c_char, P) -> c_int,
    set_new: unsafe extern "C" fn(P) -> P,
    set_add: unsafe extern "C" fn(P, P) -> c_int,
    from_i64: unsafe extern "C" fn(i64) -> P,
    as_i64: unsafe extern "C" fn(P) -> i64,
    from_f64: unsafe extern "C" fn(f64) -> P,
    as_f64: unsafe extern "C" fn(P) -> f64,
    from_bool: unsafe extern "C" fn(c_long) -> P,
    from_utf8: unsafe extern "C" fn(*const c_char, isize) -> P,
    as_utf8: unsafe extern "C" fn(P, *mut isize) -> *const c_char,
    bytes_new: unsafe extern "C" fn(*const c_char, isize) -> P,
    bytes_get: unsafe extern "C" fn(P, *mut *mut c_char, *mut isize) -> c_int,
    err_occurred: unsafe extern "C" fn() -> P,
    err_fetch: unsafe extern "C" fn(*mut P, *mut P, *mut P),
    err_normalize: unsafe extern "C" fn(*mut P, *mut P, *mut P),
    incref: unsafe extern "C" fn(P),
    decref: unsafe extern "C" fn(P),
    /// `__main__`'s namespace: where pylib.eval, pylib.run and pylib.share work
    globals: usize,
    /// Python's `None`, `sys`, and `numpy` once it was asked for (0: not yet)
    none: usize,
    sys: usize,
}

// SAFETY: the raw addresses are only used while holding the GIL.
unsafe impl Send for Api {}
unsafe impl Sync for Api {}

static API: OnceLock<Result<Api, String>> = OnceLock::new();

thread_local! {
    /// the Python objects the program holds, by handle (1, 2, 3, ...)
    static HANDLES: RefCell<(HashMap<i64, usize>, i64)> = RefCell::new((HashMap::new(), 0));
    /// handles made by `random.randint(...)` after `import pylib.random`: the conversion
    /// that takes them lets them go, so a loop does not pile up Python objects
    static TEMPS: RefCell<std::collections::HashSet<i64>> = RefCell::new(std::collections::HashSet::new());
    /// numpy, once a conversion needed it (0 when it is not installed)
    static NUMPY: RefCell<Option<usize>> = const { RefCell::new(None) };
}

/// What the probe prints: run by the Python that pylib will load.
const PROBE: &str = r#"
import sys, os, json, sysconfig, platform
v = sys.version_info
lib = ""
if os.name == "nt":
    for d in (sys.base_prefix, os.path.dirname(sys.executable)):
        p = os.path.join(d, "python%d%d.dll" % (v[0], v[1]))
        if os.path.exists(p):
            lib = p
            break
else:
    g = sysconfig.get_config_var
    for d, n in ((g("LIBDIR"), g("LDLIBRARY")), (g("LIBDIR"), g("INSTSONAME")), (g("PYTHONFRAMEWORKPREFIX"), g("LDLIBRARY"))):
        if d and n and not n.endswith(".a"):
            p = os.path.join(d, n)
            if os.path.exists(p):
                lib = p
                break
print(json.dumps({"lib": lib, "home": sys.base_prefix, "path": sys.path[1:], "exe": sys.executable, "version": platform.python_version()}))
"#;

struct Found {
    lib: String,
    home: String,
    path: Vec<String>,
    exe: String,
}

/// The Pythons to try, in order: GLOBW_PYTHON alone when it is set.
fn candidates() -> Vec<(String, Vec<String>)> {
    if let Ok(p) = std::env::var("GLOBW_PYTHON") {
        return vec![(p, vec![])];
    }
    if cfg!(windows) {
        // "python" first: "python3" is often the Microsoft Store's, whose DLL cannot be loaded from outside
        vec![("python".into(), vec![]), ("py".into(), vec!["-3".into()]), ("python3".into(), vec![])]
    } else {
        vec![("python3".into(), vec![]), ("python".into(), vec![])]
    }
}

/// Asks one Python where it lives and which shared library it uses.
fn probe(exe: &str, pre: &[String]) -> Result<Found, String> {
    let out = std::process::Command::new(exe).args(pre).arg("-c").arg(PROBE).output().map_err(|_| format!("{} (not found)", exe))?;
    if !out.status.success() {
        return Err(format!("{} (did not run)", exe));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let j = text
        .lines()
        .rev()
        .find(|l| l.starts_with('{'))
        .and_then(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .ok_or_else(|| format!("{} (no answer)", exe))?;
    let s = |k: &str| j[k].as_str().unwrap_or("").to_string();
    if s("lib").is_empty() {
        return Err(format!("Python {} at {} (built without a shared library)", s("version"), s("exe")));
    }
    let path = j["path"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    Ok(Found { lib: s("lib"), home: s("home"), path, exe: s("exe") })
}

fn load_library(path: &str) -> Result<libloading::Library, String> {
    let err = |e: libloading::Error| format!("pylib: cannot load {}: {}", path, e);
    #[cfg(windows)]
    {
        // the Python folder holds the DLLs python3XX.dll itself needs
        use libloading::os::windows::{Library, LOAD_WITH_ALTERED_SEARCH_PATH};
        // SAFETY: loading the Python library found above; reached only with --allow-run
        unsafe { Library::load_with_flags(path, LOAD_WITH_ALTERED_SEARCH_PATH).map(Into::into).map_err(err) }
    }
    #[cfg(unix)]
    {
        // global symbols: Python's own extension modules (numpy, ...) link against them
        use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_NOW};
        // SAFETY: as above
        unsafe { Library::open(Some(path), RTLD_NOW | RTLD_GLOBAL).map(Into::into).map_err(err) }
    }
}

fn start() -> Result<Api, String> {
    // the first Python that answers and whose library loads
    let mut failed = Vec::new();
    let mut chosen = None;
    for (exe, pre) in candidates() {
        match probe(&exe, &pre).and_then(|f| load_library(&f.lib).map(|lib| (f, lib))) {
            Ok(x) => {
                chosen = Some(x);
                break;
            }
            Err(e) => failed.push(e),
        }
    }
    let Some((found, lib)) = chosen else {
        return Err(format!(
            "pylib: no usable Python found (tried {}); install Python 3 from python.org, or set GLOBW_PYTHON to the path of a python executable",
            failed.join(", ")
        ));
    };
    macro_rules! sym {
        ($name:literal) => {{
            // SAFETY: the symbol has the C signature of the field it is stored in
            let s = unsafe { lib.get(concat!($name, "\0").as_bytes()) }.map_err(|e| format!("pylib: {} has no {} ({})", found.lib, $name, e))?;
            *s
        }};
    }
    let initialize: unsafe extern "C" fn(c_int) = sym!("Py_InitializeEx");
    let is_initialized: unsafe extern "C" fn() -> c_int = sym!("Py_IsInitialized");
    let save_thread: unsafe extern "C" fn() -> *mut c_void = sym!("PyEval_SaveThread");
    let add_module: unsafe extern "C" fn(*const c_char) -> P = sym!("PyImport_AddModule");
    let module_dict: unsafe extern "C" fn(P) -> P = sym!("PyModule_GetDict");
    let mut api = Api {
        gil_ensure: sym!("PyGILState_Ensure"),
        gil_release: sym!("PyGILState_Release"),
        version: sym!("Py_GetVersion"),
        import: sym!("PyImport_ImportModule"),
        run_string: sym!("PyRun_StringFlags"),
        get_attr: sym!("PyObject_GetAttrString"),
        set_attr: sym!("PyObject_SetAttrString"),
        has_attr: sym!("PyObject_HasAttrString"),
        call: sym!("PyObject_Call"),
        str_of: sym!("PyObject_Str"),
        is_true: sym!("PyObject_IsTrue"),
        size: sym!("PyObject_Size"),
        get_item: sym!("PyObject_GetItem"),
        get_iter: sym!("PyObject_GetIter"),
        iter_next: sym!("PyIter_Next"),
        seq_check: sym!("PySequence_Check"),
        seq_item: sym!("PySequence_GetItem"),
        tuple_new: sym!("PyTuple_New"),
        tuple_set: sym!("PyTuple_SetItem"),
        list_new: sym!("PyList_New"),
        list_set: sym!("PyList_SetItem"),
        dict_new: sym!("PyDict_New"),
        dict_set: sym!("PyDict_SetItem"),
        dict_set_str: sym!("PyDict_SetItemString"),
        set_new: sym!("PySet_New"),
        set_add: sym!("PySet_Add"),
        from_i64: sym!("PyLong_FromLongLong"),
        as_i64: sym!("PyLong_AsLongLong"),
        from_f64: sym!("PyFloat_FromDouble"),
        as_f64: sym!("PyFloat_AsDouble"),
        from_bool: sym!("PyBool_FromLong"),
        from_utf8: sym!("PyUnicode_FromStringAndSize"),
        as_utf8: sym!("PyUnicode_AsUTF8AndSize"),
        bytes_new: sym!("PyBytes_FromStringAndSize"),
        bytes_get: sym!("PyBytes_AsStringAndSize"),
        err_occurred: sym!("PyErr_Occurred"),
        err_fetch: sym!("PyErr_Fetch"),
        err_normalize: sym!("PyErr_NormalizeException"),
        incref: sym!("Py_IncRef"),
        decref: sym!("Py_DecRef"),
        globals: 0,
        none: 0,
        sys: 0,
        _lib: lib,
    };
    // SAFETY: Python's documented embedding sequence, on this thread, once
    unsafe {
        if is_initialized() == 0 {
            // Python finds its standard library from PYTHONHOME; set only while it starts
            let had_home = std::env::var_os("PYTHONHOME").is_some();
            if !had_home {
                std::env::set_var("PYTHONHOME", &found.home);
            }
            initialize(0); // 0: leave Ctrl+C to Globw
            if !had_home {
                std::env::remove_var("PYTHONHOME");
            }
        } else {
            (api.gil_ensure)();
        }
        let main = add_module(c"__main__".as_ptr());
        let globals = module_dict(main);
        api.globals = globals as usize;
        // the search path of the probed Python (its site-packages, a venv's too)
        let paths = serde_json::to_string(&found.path).unwrap_or_else(|_| "[]".into());
        let exe = serde_json::to_string(&found.exe).unwrap_or_else(|_| "\"\"".into());
        let setup = format!(
            "import sys, json, os\nsys.path[:] = json.loads({paths:?}) or sys.path\nsys.argv = ['gw']\nsys.executable = json.loads({exe:?})\nos.environ.pop('PYTHONHOME', None) if {} else None\ntry:\n    sys.stdout.reconfigure(line_buffering=True)\nexcept Exception:\n    pass\n",
            if std::env::var_os("PYTHONHOME").is_none() { "True" } else { "False" }
        );
        let code = CString::new(setup).map_err(|_| "pylib: bad start-up code".to_string())?;
        let r = (api.run_string)(code.as_ptr(), FILE_INPUT, globals, globals, std::ptr::null_mut());
        if r.is_null() {
            return Err(error(&api));
        }
        (api.decref)(r);
        let none = (api.run_string)(c"None".as_ptr(), EVAL_INPUT, globals, globals, std::ptr::null_mut());
        api.none = none as usize;
        api.sys = (api.import)(c"sys".as_ptr()) as usize;
        save_thread(); // let go of the GIL: each call takes it again
    }
    Ok(api)
}

fn api() -> Result<&'static Api, String> {
    API.get_or_init(start).as_ref().map_err(Clone::clone)
}

/// The Python exception that is pending, as a Globw error message (and cleared).
fn error(a: &Api) -> String {
    // SAFETY: called with the GIL held
    unsafe {
        if (a.err_occurred)().is_null() {
            return "pylib: Python failed without saying why".into();
        }
        let (mut t, mut v, mut tb): (P, P, P) = (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        (a.err_fetch)(&mut t, &mut v, &mut tb);
        (a.err_normalize)(&mut t, &mut v, &mut tb);
        let name = if t.is_null() { None } else { attr_text(a, t, "__name__") };
        let msg = if v.is_null() { String::new() } else { text_of(a, v).unwrap_or_default() };
        for p in [t, v, tb] {
            if !p.is_null() {
                (a.decref)(p);
            }
        }
        let name = name.unwrap_or_else(|| "Exception".into());
        if msg.is_empty() {
            format!("Python raised {}", name)
        } else {
            format!("Python raised {}: {}", name, msg)
        }
    }
}

/// str(o), or None after clearing an error.
unsafe fn text_of(a: &Api, o: P) -> Option<String> {
    let s = (a.str_of)(o);
    if s.is_null() {
        let _ = error(a);
        return None;
    }
    let mut n: isize = 0;
    let p = (a.as_utf8)(s, &mut n);
    let out = if p.is_null() {
        let _ = error(a);
        None
    } else {
        Some(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, n as usize)).into_owned())
    };
    (a.decref)(s);
    out
}

unsafe fn attr_text(a: &Api, o: P, name: &str) -> Option<String> {
    let c = CString::new(name).ok()?;
    let x = (a.get_attr)(o, c.as_ptr());
    if x.is_null() {
        let _ = error(a);
        return None;
    }
    let t = text_of(a, x);
    (a.decref)(x);
    t
}

/// Runs `f` holding the GIL, then flushes Python's stdout so its prints come in
/// order with Globw's (Globw flushes its own before every pylib call).
fn with_gil<T>(f: impl FnOnce(&Api) -> Result<T, String>) -> Result<T, String> {
    let a = api()?;
    // SAFETY: the GIL is taken and given back around every use of the API
    unsafe {
        let g = (a.gil_ensure)();
        let r = f(a);
        let out = (a.get_attr)(a.sys as P, c"stdout".as_ptr());
        if out.is_null() {
            let _ = error(a);
        } else {
            let fl = (a.get_attr)(out, c"flush".as_ptr());
            if !fl.is_null() {
                let empty = (a.tuple_new)(0);
                let x = (a.call)(fl, empty, std::ptr::null_mut());
                if x.is_null() {
                    let _ = error(a);
                } else {
                    (a.decref)(x);
                }
                (a.decref)(empty);
                (a.decref)(fl);
            } else {
                let _ = error(a);
            }
            (a.decref)(out);
        }
        (a.gil_release)(g);
        r
    }
}

/// A new reference becomes a handle (or the pending error, when it is null).
fn keep(a: &Api, o: P) -> Result<i64, String> {
    if o.is_null() {
        return Err(error(a));
    }
    Ok(HANDLES.with(|h| {
        let mut h = h.borrow_mut();
        h.1 += 1;
        let id = h.1;
        h.0.insert(id, o as usize);
        id
    }))
}

fn obj(h: i64) -> Result<P, String> {
    HANDLES.with(|t| t.borrow().0.get(&h).map(|&p| p as P)).ok_or_else(|| format!("pylib: {} is not a Python object (was it freed?)", h))
}

fn cstr(s: &str, what: &str) -> Result<CString, String> {
    CString::new(s).map_err(|_| format!("pylib: the {} contains a null character", what))
}

// ---------------------------------------------------------------- Globw values -> Python

/// A new Python object for a Globw value.
unsafe fn to_py(a: &Api, v: &Value) -> Result<P, String> {
    let o = match v {
        Value::Null => {
            (a.incref)(a.none as P);
            a.none as P
        }
        Value::Int(n) => (a.from_i64)(*n),
        Value::Real(x) => (a.from_f64)(*x),
        Value::Bool(b) => (a.from_bool)(*b as c_long),
        Value::Str(s) => (a.from_utf8)(s.as_ptr() as *const c_char, s.len() as isize),
        Value::Seq(items) => list_of(a, &items.borrow())?,
        Value::Packed(p) => list_of(a, &p.borrow().values())?,
        Value::Dict(d) => {
            let d = d.borrow();
            let o = (a.dict_new)();
            if o.is_null() {
                return Err(error(a));
            }
            for (k, x) in d.keys().zip(d.values()) {
                let kk = to_py(a, &k.value())?;
                let xx = match to_py(a, x) {
                    Ok(p) => p,
                    Err(e) => {
                        (a.decref)(kk);
                        (a.decref)(o);
                        return Err(e);
                    }
                };
                let r = (a.dict_set)(o, kk, xx);
                (a.decref)(kk);
                (a.decref)(xx);
                if r != 0 {
                    (a.decref)(o);
                    return Err(error(a));
                }
            }
            o
        }
        Value::Set(d) => {
            let o = (a.set_new)(std::ptr::null_mut());
            if o.is_null() {
                return Err(error(a));
            }
            for k in d.borrow().keys() {
                let kk = to_py(a, &k.value())?;
                let r = (a.set_add)(o, kk);
                (a.decref)(kk);
                if r != 0 {
                    (a.decref)(o);
                    return Err(error(a));
                }
            }
            o
        }
        Value::Floats(data, shape) => {
            let np = numpy(a)?;
            let data = data.borrow();
            let bytes = (a.bytes_new)(data.as_ptr() as *const c_char, (data.len() * 8) as isize);
            if bytes.is_null() {
                return Err(error(a));
            }
            let kind = (a.from_utf8)(c"float64".as_ptr(), 7);
            let flat = call_attr(a, np, "frombuffer", &[bytes, kind]);
            (a.decref)(kind);
            (a.decref)(bytes);
            let flat = flat?;
            let dims = (a.tuple_new)(shape.len() as isize);
            for (i, &n) in shape.iter().enumerate() {
                (a.tuple_set)(dims, i as isize, (a.from_i64)(n as i64));
            }
            let shaped = call_attr(a, flat, "reshape", &[dims]);
            (a.decref)(flat);
            (a.decref)(dims);
            let shaped = shaped?;
            // a copy Python owns and may write to (frombuffer's view is read-only)
            let own = call_attr(a, shaped, "copy", &[]);
            (a.decref)(shaped);
            own?
        }
        _ => return Err("pylib: this kind of value cannot go to Python (objects and functions stay in Globw)".into()),
    };
    if o.is_null() {
        return Err(error(a));
    }
    Ok(o)
}

unsafe fn list_of(a: &Api, items: &[Value]) -> Result<P, String> {
    let o = (a.list_new)(items.len() as isize);
    if o.is_null() {
        return Err(error(a));
    }
    for (i, x) in items.iter().enumerate() {
        match to_py(a, x) {
            Ok(p) => {
                (a.list_set)(o, i as isize, p); // steals p
            }
            Err(e) => {
                (a.decref)(o);
                return Err(e);
            }
        }
    }
    Ok(o)
}

/// o.name(*args), the args borrowed (not stolen).
unsafe fn call_attr(a: &Api, o: P, name: &str, args: &[P]) -> Result<P, String> {
    let c = cstr(name, "name")?;
    let f = (a.get_attr)(o, c.as_ptr());
    if f.is_null() {
        return Err(error(a));
    }
    let r = call_obj(a, f, args);
    (a.decref)(f);
    r
}

/// f(*args), the args borrowed.
unsafe fn call_obj(a: &Api, f: P, args: &[P]) -> Result<P, String> {
    let t = (a.tuple_new)(args.len() as isize);
    if t.is_null() {
        return Err(error(a));
    }
    for (i, &x) in args.iter().enumerate() {
        (a.incref)(x);
        (a.tuple_set)(t, i as isize, x); // steals the new reference
    }
    let r = (a.call)(f, t, std::ptr::null_mut());
    (a.decref)(t);
    if r.is_null() {
        Err(error(a))
    } else {
        Ok(r)
    }
}

/// numpy, imported once; a clear error when it is not installed.
unsafe fn numpy(a: &Api) -> Result<P, String> {
    if let Some(p) = NUMPY.with(|n| *n.borrow()) {
        return Ok(p as P);
    }
    let np = (a.import)(c"numpy".as_ptr());
    if np.is_null() {
        let _ = error(a);
        return Err("pylib: nungw arrays travel through NumPy, which is not installed (python -m pip install numpy)".into());
    }
    NUMPY.with(|n| *n.borrow_mut() = Some(np as usize));
    Ok(np)
}

// ---------------------------------------------------------------- the builtins

pub(super) fn py_version() -> Result<String, String> {
    with_gil(|a| {
        // SAFETY: Py_GetVersion returns a static string
        let v = unsafe { CStr::from_ptr((a.version)()) }.to_string_lossy();
        Ok(v.split_whitespace().next().unwrap_or("").to_string())
    })
}

pub(super) fn py_module(name: &str) -> Result<i64, String> {
    let c = cstr(name, "module name")?;
    with_gil(|a| {
        // SAFETY: GIL held
        let m = unsafe { (a.import)(c.as_ptr()) };
        if m.is_null() {
            let e = error(a);
            if e.contains("ModuleNotFoundError") {
                let top = name.split('.').next().unwrap_or(name);
                return Err(format!("{} (install it with: python -m pip install {})", e, top));
            }
            return Err(e);
        }
        keep(a, m)
    })
}

fn run_code(code: &str, mode: c_int) -> Result<Option<i64>, String> {
    let c = cstr(code, "code")?;
    with_gil(|a| {
        // SAFETY: GIL held; globals is __main__'s dict
        let r = unsafe { (a.run_string)(c.as_ptr(), mode, a.globals as P, a.globals as P, std::ptr::null_mut()) };
        if mode == EVAL_INPUT {
            keep(a, r).map(Some)
        } else if r.is_null() {
            Err(error(a))
        } else {
            unsafe { (a.decref)(r) };
            Ok(None)
        }
    })
}

pub(super) fn py_eval(expr: &str) -> Result<i64, String> {
    run_code(expr, EVAL_INPUT).map(|h| h.unwrap_or(0))
}

pub(super) fn py_run(code: &str) -> Result<(), String> {
    run_code(code, FILE_INPUT).map(|_| ())
}

pub(super) fn py_get(h: i64, name: &str) -> Result<i64, String> {
    let o = obj(h)?;
    let c = cstr(name, "name")?;
    with_gil(|a| keep(a, unsafe { (a.get_attr)(o, c.as_ptr()) }))
}

pub(super) fn py_set(h: i64, name: &str, v: i64) -> Result<(), String> {
    let (o, x) = (obj(h)?, obj(v)?);
    let c = cstr(name, "name")?;
    with_gil(|a| if unsafe { (a.set_attr)(o, c.as_ptr(), x) } != 0 { Err(error(a)) } else { Ok(()) })
}

/// Binds a handle's object to a name in the namespace of pylib.eval and pylib.run.
pub(super) fn py_share(name: &str, h: i64) -> Result<(), String> {
    let o = obj(h)?;
    let c = cstr(name, "name")?;
    with_gil(|a| if unsafe { (a.dict_set_str)(a.globals as P, c.as_ptr(), o) } != 0 { Err(error(a)) } else { Ok(()) })
}

/// f(values...): plain Globw values, turned into Python objects.
pub(super) fn py_call(h: i64, method: Option<&str>, values: &[Value]) -> Result<i64, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let mut args = Vec::with_capacity(values.len());
        for v in values {
            match to_py(a, v) {
                Ok(p) => args.push(p),
                Err(e) => {
                    args.iter().for_each(|&p| (a.decref)(p));
                    return Err(e);
                }
            }
        }
        let r = match method {
            Some(m) => call_attr(a, o, m, &args),
            None => call_obj(a, o, &args),
        };
        args.iter().for_each(|&p| (a.decref)(p));
        keep(a, r?)
    })
}

/// f(handles...): the arguments are Python objects the program already holds.
pub(super) fn py_call_with(h: i64, method: Option<&str>, handles: &[i64]) -> Result<i64, String> {
    let o = obj(h)?;
    let args = handles.iter().map(|&x| obj(x)).collect::<Result<Vec<_>, _>>()?;
    with_gil(|a| unsafe {
        let r = match method {
            Some(m) => call_attr(a, o, m, &args),
            None => call_obj(a, o, &args),
        };
        keep(a, r?)
    })
}

pub(super) fn py_value(v: &Value) -> Result<i64, String> {
    with_gil(|a| {
        let o = unsafe { to_py(a, v) }?;
        keep(a, o)
    })
}

/// o[i] for a sequence (i counted from 1, as in Globw) or o[key] for a mapping.
pub(super) fn py_item(h: i64, k: &Value) -> Result<i64, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let mapping = (a.has_attr)(o, c"keys".as_ptr()) != 0;
        let r = match k {
            Value::Int(i) if !mapping && (a.seq_check)(o) != 0 => {
                if *i < 1 {
                    return Err(format!("pylib.item: positions start at 1, not {}", i));
                }
                (a.seq_item)(o, (*i - 1) as isize)
            }
            _ => {
                let key = to_py(a, k)?;
                let r = (a.get_item)(o, key);
                (a.decref)(key);
                r
            }
        };
        keep(a, r)
    })
}

pub(super) fn py_len(h: i64) -> Result<i64, String> {
    let o = obj(h)?;
    with_gil(|a| {
        let n = unsafe { (a.size)(o) };
        if n < 0 {
            Err(error(a))
        } else {
            Ok(n as i64)
        }
    })
}

pub(super) fn py_is_none(h: i64) -> Result<bool, String> {
    let o = obj(h)?;
    Ok(api()?.none as P == o)
}

fn py_to_int_held(h: i64) -> Result<i64, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let n = (a.as_i64)(o);
        if n == -1 && !(a.err_occurred)().is_null() {
            return Err(format!("pylib.to_int: {}", error(a)));
        }
        Ok(n)
    })
}

fn py_to_real_held(h: i64) -> Result<f64, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let x = (a.as_f64)(o);
        if x == -1.0 && !(a.err_occurred)().is_null() {
            return Err(format!("pylib.to_float: {}", error(a)));
        }
        Ok(x)
    })
}

fn py_to_text_held(h: i64) -> Result<String, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let s = (a.str_of)(o);
        if s.is_null() {
            return Err(error(a));
        }
        let mut n: isize = 0;
        let p = (a.as_utf8)(s, &mut n);
        let r = if p.is_null() {
            Err(error(a))
        } else {
            Ok(String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, n as usize)).into_owned())
        };
        (a.decref)(s);
        r
    })
}

fn py_to_bool_held(h: i64) -> Result<bool, String> {
    let o = obj(h)?;
    with_gil(|a| match unsafe { (a.is_true)(o) } {
        -1 => Err(error(a)),
        n => Ok(n == 1),
    })
}

/// The items of any Python iterable, each turned by `each`.
fn py_items<T>(h: i64, what: &str, each: impl Fn(&Api, P) -> Result<T, String>) -> Result<Vec<T>, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let it = (a.get_iter)(o);
        if it.is_null() {
            return Err(format!("{}: {}", what, error(a)));
        }
        let mut out = Vec::new();
        loop {
            let x = (a.iter_next)(it);
            if x.is_null() {
                break;
            }
            let r = each(a, x);
            (a.decref)(x);
            match r {
                Ok(v) => out.push(v),
                Err(e) => {
                    (a.decref)(it);
                    return Err(format!("{}: item {}: {}", what, out.len() + 1, e));
                }
            }
        }
        (a.decref)(it);
        if !(a.err_occurred)().is_null() {
            return Err(format!("{}: {}", what, error(a)));
        }
        Ok(out)
    })
}

fn py_to_ints_held(h: i64) -> Result<Vec<Value>, String> {
    py_items(h, "pylib.to_ints", |a, x| unsafe {
        let n = (a.as_i64)(x);
        if n == -1 && !(a.err_occurred)().is_null() {
            return Err(error(a));
        }
        Ok(Value::Int(n))
    })
}

fn py_to_reals_held(h: i64) -> Result<Vec<Value>, String> {
    py_items(h, "pylib.to_floats", |a, x| unsafe {
        let v = (a.as_f64)(x);
        if v == -1.0 && !(a.err_occurred)().is_null() {
            return Err(error(a));
        }
        Ok(Value::Real(v))
    })
}

fn py_to_texts_held(h: i64) -> Result<Vec<Value>, String> {
    py_items(h, "pylib.to_texts", |a, x| unsafe {
        text_of(a, x).map(|s| Value::Str(Rc::from(s))).ok_or_else(|| "it cannot be shown as text".to_string())
    })
}

/// Any array-like Python object (a NumPy array, nested lists) as a nungw array.
fn py_to_nungw_held(h: i64) -> Result<Value, String> {
    let o = obj(h)?;
    with_gil(|a| unsafe {
        let np = numpy(a)?;
        let f64s = (a.from_utf8)(c"float64".as_ptr(), 7);
        let arr = call_attr(a, np, "ascontiguousarray", &[o, f64s]);
        (a.decref)(f64s);
        let arr = arr.map_err(|e| format!("pylib.to_nungw: {}", e))?;
        let shape_o = (a.get_attr)(arr, c"shape".as_ptr());
        let mut shape = Vec::new();
        if !shape_o.is_null() {
            let n = (a.size)(shape_o);
            for i in 0..n.max(0) {
                let d = (a.seq_item)(shape_o, i);
                shape.push((a.as_i64)(d).max(0) as usize);
                (a.decref)(d);
            }
            (a.decref)(shape_o);
        }
        let bytes = call_attr(a, arr, "tobytes", &[]);
        (a.decref)(arr);
        let bytes = bytes?;
        let (mut p, mut n): (*mut c_char, isize) = (std::ptr::null_mut(), 0);
        if (a.bytes_get)(bytes, &mut p, &mut n) != 0 {
            (a.decref)(bytes);
            return Err(error(a));
        }
        let raw = std::slice::from_raw_parts(p as *const u8, n as usize);
        let data: Vec<f64> = raw.chunks_exact(8).map(|c| f64::from_ne_bytes(c.try_into().unwrap())).collect();
        (a.decref)(bytes);
        if shape.is_empty() {
            shape.push(data.len()); // a single number: a 1-element array
        }
        Ok(Value::Floats(Rc::new(RefCell::new(data)), Rc::new(shape)))
    })
}

/// A temporary handle (from a call through `import pylib.x`) is let go once converted.
fn release(h: i64) {
    if TEMPS.with(|t| t.borrow_mut().remove(&h)) {
        let _ = py_free(h);
    }
}

/// `module.attr` (attr may be a dotted chain), as a new reference.
unsafe fn path_attr(a: &Api, module: &str, attr: &str) -> Result<P, String> {
    let c = cstr(module, "module name")?;
    let mut o = (a.import)(c.as_ptr());
    if o.is_null() {
        let e = error(a);
        if e.contains("ModuleNotFoundError") {
            let top = module.split('.').next().unwrap_or(module);
            return Err(format!("{} (install it with: python -m pip install {})", e, top));
        }
        return Err(e);
    }
    let mut path = module.to_string();
    for part in attr.split('.') {
        let name = cstr(part, "name")?;
        let next = (a.get_attr)(o, name.as_ptr());
        (a.decref)(o);
        if next.is_null() {
            let e = error(a);
            return Err(if e.contains("AttributeError") {
                format!("Python's {} has no \"{}\"", path, part)
            } else {
                e
            });
        }
        path.push('.');
        path.push_str(part);
        o = next;
    }
    Ok(o)
}

fn temp(h: i64) -> i64 {
    TEMPS.with(|t| t.borrow_mut().insert(h));
    h
}

/// `random.randint(1, 100)` after `import pylib.random`.
pub(super) fn py_path_call(module: &str, attr: &str, values: &[Value]) -> Result<i64, String> {
    with_gil(|a| unsafe {
        let f = path_attr(a, module, attr)?;
        let mut args = Vec::with_capacity(values.len());
        for v in values {
            match to_py(a, v) {
                Ok(p) => args.push(p),
                Err(e) => {
                    args.iter().for_each(|&p| (a.decref)(p));
                    (a.decref)(f);
                    return Err(e);
                }
            }
        }
        let r = call_obj(a, f, &args);
        args.iter().for_each(|&p| (a.decref)(p));
        (a.decref)(f);
        keep(a, r?)
    })
    .map(temp)
}

/// f(positional..., name = value...): the last `names.len()` values are the named ones.
unsafe fn call_named(a: &Api, f: P, values: &[Value], names: &[&str]) -> Result<P, String> {
    let split = values.len() - names.len();
    let t = (a.tuple_new)(split as isize);
    if t.is_null() {
        return Err(error(a));
    }
    let d = (a.dict_new)();
    if d.is_null() {
        (a.decref)(t);
        return Err(error(a));
    }
    let done = |r: Result<P, String>| {
        (a.decref)(t);
        (a.decref)(d);
        r
    };
    for (i, v) in values[..split].iter().enumerate() {
        match to_py(a, v) {
            Ok(p) => {
                (a.tuple_set)(t, i as isize, p); // steals p
            }
            Err(e) => return done(Err(e)),
        }
    }
    for (name, v) in names.iter().zip(&values[split..]) {
        let key = match cstr(name, "name") {
            Ok(k) => k,
            Err(e) => return done(Err(e)),
        };
        let p = match to_py(a, v) {
            Ok(p) => p,
            Err(e) => return done(Err(e)),
        };
        let r = (a.dict_set_str)(d, key.as_ptr(), p);
        (a.decref)(p);
        if r != 0 {
            return done(Err(error(a)));
        }
    }
    let r = (a.call)(f, t, d);
    done(if r.is_null() { Err(error(a)) } else { Ok(r) })
}

fn split_names(names: &str) -> Vec<&str> {
    names.split(',').filter(|n| !n.is_empty()).collect()
}

/// `random.sample(xs, k = 2)` after `import pylib.random`.
pub(super) fn py_path_call_named(module: &str, attr: &str, names: &str, values: &[Value]) -> Result<i64, String> {
    let names = split_names(names);
    with_gil(|a| unsafe {
        let f = path_attr(a, module, attr)?;
        let r = call_named(a, f, values, &names);
        (a.decref)(f);
        keep(a, r?)
    })
    .map(temp)
}

/// `pylib.call(f, x, name = value)` and `pylib.method(o, "m", x, name = value)`.
pub(super) fn py_call_named(h: i64, method: Option<&str>, names: &str, values: &[Value]) -> Result<i64, String> {
    let o = obj(h)?;
    let names = split_names(names);
    with_gil(|a| unsafe {
        let f = match method {
            Some(m) => {
                let c = cstr(m, "name")?;
                let f = (a.get_attr)(o, c.as_ptr());
                if f.is_null() {
                    return Err(error(a));
                }
                f
            }
            None => {
                (a.incref)(o);
                o
            }
        };
        let r = call_named(a, f, values, &names);
        (a.decref)(f);
        keep(a, r?)
    })
}

/// `math.pi` after `import pylib.math as pymath`.
pub(super) fn py_path_get(module: &str, attr: &str) -> Result<i64, String> {
    with_gil(|a| unsafe {
        let o = path_attr(a, module, attr)?;
        keep(a, o)
    })
    .map(temp)
}

pub(super) fn py_free(h: i64) -> Result<(), String> {
    TEMPS.with(|t| t.borrow_mut().remove(&h));
    let o = HANDLES.with(|t| t.borrow_mut().0.remove(&h)).ok_or_else(|| format!("pylib.free: {} is not a Python object", h))?;
    with_gil(|a| {
        unsafe { (a.decref)(o as P) };
        Ok(())
    })
}

pub(super) fn py_to_int(h: i64) -> Result<i64, String> {
    let r = py_to_int_held(h);
    release(h);
    r
}

pub(super) fn py_to_real(h: i64) -> Result<f64, String> {
    let r = py_to_real_held(h);
    release(h);
    r
}

pub(super) fn py_to_text(h: i64) -> Result<String, String> {
    let r = py_to_text_held(h);
    release(h);
    r
}

pub(super) fn py_to_bool(h: i64) -> Result<bool, String> {
    let r = py_to_bool_held(h);
    release(h);
    r
}

pub(super) fn py_to_ints(h: i64) -> Result<Vec<Value>, String> {
    let r = py_to_ints_held(h);
    release(h);
    r
}

pub(super) fn py_to_reals(h: i64) -> Result<Vec<Value>, String> {
    let r = py_to_reals_held(h);
    release(h);
    r
}

pub(super) fn py_to_texts(h: i64) -> Result<Vec<Value>, String> {
    let r = py_to_texts_held(h);
    release(h);
    r
}

pub(super) fn py_to_nungw(h: i64) -> Result<Value, String> {
    let r = py_to_nungw_held(h);
    release(h);
    r
}
