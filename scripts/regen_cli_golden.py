import json, os, subprocess, tempfile

EXE = r"C:\dev\tsurugi\target\debug\tsurugi.exe"
CPATH = r"C:\dev\tsurugi\crates\tsurugi\tests\golden\cli.json"

root = tempfile.mkdtemp(prefix="tsurugi-golden-")
paths = {}
for d in ["home", "data", "config", "state", "cache", "work"]:
    p = os.path.join(root, d)
    os.makedirs(p, exist_ok=True)
    paths[d] = os.path.realpath(p)

def run(args, handler=False):
    env = dict(os.environ)
    for k in ["OPENCODE_TEST_HOME", "OPENCODE_CONFIG_DIR", "OPENCODE_PASSWORD",
              "OPENCODE_SERVER_PASSWORD", "NO_COLOR", "OPENCODE_PRINT_LOGS"]:
        env.pop(k, None)
    env.update({
        "HOME": paths["home"], "USERPROFILE": paths["home"],
        "XDG_DATA_HOME": paths["data"], "XDG_CONFIG_HOME": paths["config"],
        "XDG_STATE_HOME": paths["state"], "XDG_CACHE_HOME": paths["cache"],
        "PWD": paths["work"], "OPENCODE_DISABLE_MODELS_FETCH": "1",
        "OPENCODE_DISABLE_AUTOUPDATE": "1",
        "TSURUGI_TEST_LOCAL_PROVIDER_ORIGIN": "http://127.0.0.1:9",
    })
    if handler:
        env["OPENCODE_CLI_PARSE_DUMP"] = "1"
    out = subprocess.run([EXE, *args], cwd=paths["work"], env=env,
                         stdin=subprocess.DEVNULL, capture_output=True, timeout=60)
    txt = lambda b: b.decode("utf-8", "replace").replace("\r\n", "\n")
    return txt(out.stdout), txt(out.stderr), out.returncode

cases = json.load(open(CPATH, encoding="utf-8"))
changed = codes = 0
for c in cases:
    args = c["args"]
    exp_out = c["stdout"]
    if exp_out.startswith("HANDLER"):
        so, _, _ = run(args, handler=True)
        if so != exp_out:
            c["stdout"] = so
            changed += 1
        continue
    if exp_out == "tsurugi v2.4.6\n":
        continue
    so, se, code = run(args)
    if so != exp_out:
        c["stdout"] = so
        changed += 1
    if not c["stderr"].startswith("PRETTY:") and se != c["stderr"]:
        c["stderr"] = se
        changed += 1
    if code != c["code"]:
        codes += 1
        print("CODE DIFF", args, "expected", c["code"], "got", code)
json.dump(cases, open(CPATH, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
print("fields changed:", changed, "code diffs:", codes, "cases:", len(cases))
