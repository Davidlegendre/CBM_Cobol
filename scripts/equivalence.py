"""Compile originals and both conversion paths; compare bytes and exit statuses."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
COBC = os.environ.get("COBC", "cobc")
SUFFIX = ".exe" if os.name == "nt" else ""

def run(*args):
    try:
        return subprocess.run([str(x) for x in args], cwd=ROOT, check=True,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    except subprocess.CalledProcessError as error:
        print(error.stdout.decode(errors="replace"))
        print(error.stderr.decode(errors="replace"))
        raise

def execute(executable):
    result = subprocess.run([str(executable)], cwd=executable.parent,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=10)
    return result.returncode, result.stdout, result.stderr

def compile_cobol(source, output):
    run(COBC, "-free", "-x", "-o", output, source)

def main():
    if not shutil.which(COBC):
        raise SystemExit("GnuCOBOL is required; install cobc or set COBC.")
    run("cargo", "build", "--locked", "-p", "cbm-cli")
    cli = ROOT / "target" / "debug" / ("cbm" + SUFFIX)
    cases = {
        "hello": b"Hello from CBM\n",
        "ledger": b"Available balance:\n004050\n000042\n",
    }
    with tempfile.TemporaryDirectory(prefix="cbm-equivalence-") as temp:
        work = Path(temp)
        for name, expected in cases.items():
            case = work / name
            case.mkdir()
            original = ROOT / "examples" / (name + ".cob")
            modern = ROOT / "examples" / (name + ".cbm")
            migrated = case / "migrated.cbm"
            generated = case / "generated.cob"
            roundtrip = case / "roundtrip.cob"
            run(cli, "migrate", original, "-o", migrated)
            run(cli, "transpile", modern, "-o", generated)
            run(cli, "transpile", migrated, "-o", roundtrip)
            results = []
            for i, source in enumerate((original, generated, roundtrip)):
                exe = case / (f"program{i}" + SUFFIX)
                compile_cobol(source, exe)
                results.append(execute(exe))
            cli_exe = case / ("cli-build" + SUFFIX)
            run(cli, "build", modern, "-o", cli_exe)
            results.append(execute(cli_exe))
            if any(result != results[0] for result in results):
                raise AssertionError(f"{name}: output mismatch: {results!r}")
            status, stdout, stderr = results[0]
            if status != 0 or stdout.replace(b"\r\n", b"\n") != expected or stderr:
                raise AssertionError(f"{name}: unexpected baseline: {results[0]!r}")
            print(f"PASS {name}: original, generated, roundtrip, cli build")
if __name__ == "__main__":
    main()
