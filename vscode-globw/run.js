// The command Run sends to the terminal (packaged with the extension).

/** The options Run may pass to gw: only these, so a setting cannot inject a command. */
const RUN_FLAGS = ['--allow-run', '--allow-read', '--allow-write', '--allow-net', '--allow-all', '--trace', '--profile'];

/** The terminal command for Run: gw, the allowed options, then the file. */
function runCommand(exe, file, args, platform) {
    const flags = (Array.isArray(args) ? args : []).filter((a, i, all) => RUN_FLAGS.includes(a) && all.indexOf(a) === i);
    const parts = [`"${exe}"`, ...flags, `"${file}"`].join(' ');
    return platform === 'win32' ? `& ${parts}` : parts;
}

module.exports = { runCommand, RUN_FLAGS };
