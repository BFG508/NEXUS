import importlib.util
import os
import pty
import select
import shutil
import subprocess
import sys
import time
from pathlib import Path

import pytest

ROOT = Path(__file__).parents[1]

spec = importlib.util.spec_from_file_location("spartanGen", ROOT / "spartanGen.py")
gen = importlib.util.module_from_spec(spec); spec.loader.exec_module(gen)


def test_generator_creates_fixed_width_unique_records(tmp_path):
    path = tmp_path / "init.txt"
    gen.generate_spartan_init_load(str(path), 50)
    lines = path.read_text().splitlines()
    assert len(lines) == 50
    assert all(len(line) == 28 for line in lines)
    assert len({line[10:20] for line in lines}) == 50


@pytest.mark.skipif(shutil.which("cobc") is None, reason="GnuCOBOL is required")
def test_import_updates_existing_assets_and_inserts_new_assets(tmp_path):
    initializer = tmp_path / "initialize.cbl"
    initializer.write_text('''identification division.
program-id. initialize-db.
environment division.
input-output section.
file-control.
    select db assign to "spartan_tactical.dat"
        organization is indexed
        record key is node-id.
data division.
file section.
fd db.
01 db-record.
    05 node-type pic x(10).
    05 node-id pic x(10).
    05 integrity pic 9(3).
    05 delta-v pic 9(5).
procedure division.
    open output db
    move "SCOUT" to node-type
    move "A-001" to node-id
    move 90 to integrity
    move 500 to delta-v
    write db-record end-write
    close db
    stop run.
''')
    programs = {
        "initialize": initializer,
        "import": ROOT / "spartan_import_tool.cbl",
        "snapshot": ROOT / "spartan_snapshot_tool.cbl",
    }
    for name, source in programs.items():
        subprocess.run(["cobc", "-x", "-free", "-o", str(tmp_path / name), str(source)], check=True, capture_output=True)
    subprocess.run([str(tmp_path / "initialize")], cwd=tmp_path, check=True)
    (tmp_path / "spartan_import.txt").write_text(
        f"{'SCOUT':<10}{'A-001':<10}07500480\n"
        f"{'RELAY':<10}{'A-002':<10}08000600\n"
    )
    subprocess.run([str(tmp_path / "import")], cwd=tmp_path, check=True)
    subprocess.run([str(tmp_path / "snapshot")], cwd=tmp_path, check=True)
    assert (tmp_path / "spartan_snapshot.txt").read_text().splitlines() == [
        f"{'SCOUT':<10}{'A-001':<10}07500480",
        f"{'RELAY':<10}{'A-002':<10}08000600",
    ]
    assert (tmp_path / "spartan_import.txt").read_text() == ""


def test_generator_reports_write_failures(tmp_path):
    target = tmp_path / "missing" / "init.txt"
    with pytest.raises(OSError):
        gen.generate_spartan_init_load(str(target), 1)
    result = subprocess.run(
        [sys.executable, str(ROOT / "spartanGen.py"), "--output", str(target)], capture_output=True
    )
    assert result.returncode == 1


needs_cobol = pytest.mark.skipif(shutil.which("cobc") is None, reason="GnuCOBOL is required")


def record(kind, node, integrity, delta_v):
    return f"{kind:<10}{node:<10}{integrity:>3}{delta_v:>5}\n"


@pytest.fixture(scope="session")
def tools(tmp_path_factory):
    directory = tmp_path_factory.mktemp("tools")
    for name in ("core", "import_tool", "snapshot_tool", "audit_tool"):
        source = ROOT / f"spartan_{name}.cbl"
        subprocess.run(["cobc", "-x", "-free", "-o", str(directory / name), str(source)], check=True)
    return directory


def run(tools, name, cwd):
    return subprocess.run([str(tools / name)], cwd=cwd, capture_output=True, text=True, timeout=20)


def boot(tools, cwd, *records):
    """Create the database with a real cold boot, then leave the terminal."""
    (cwd / "spartan_init.txt").write_text("".join(records))
    master, slave = pty.openpty()
    environment = dict(os.environ, TERM="xterm", LINES="30", COLUMNS="100", COB_EXIT_WAIT="N")
    process = subprocess.Popen(
        [str(tools / "core")], cwd=cwd, stdin=slave, stdout=slave, stderr=slave, env=environment
    )
    os.close(slave)
    try:
        deadline = time.monotonic() + 15
        sent = False
        while process.poll() is None and time.monotonic() < deadline:
            if select.select([master], [], [], 0.2)[0]:
                try:
                    os.read(master, 65536)
                except OSError:
                    break
            elif not sent:
                os.write(master, b"QUIT\r")
                sent = True
        return process.wait(timeout=5)
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        os.close(master)


@needs_cobol
def test_cold_boot_import_snapshot_and_audit(tools, tmp_path):
    assert boot(tools, tmp_path, record("SCOUT", "A-001", "090", "00500")) == 0
    (tmp_path / "spartan_import.txt").write_text(record("RELAY", "A-002", "100", "00800"))
    assert run(tools, "import_tool", tmp_path).returncode == 0
    assert run(tools, "snapshot_tool", tmp_path).returncode == 0
    assert (tmp_path / "spartan_snapshot.txt").read_text() == (
        record("SCOUT", "A-001", "090", "00500") + record("RELAY", "A-002", "100", "00800")
    )
    assert run(tools, "audit_tool", tmp_path).returncode == 0
    assert "A-002" in (tmp_path / "spartan_audit_report.txt").read_text()


@needs_cobol
@pytest.mark.parametrize("bad", [
    record("SCOUT", "A-001", "999", "00500"),
    record("SCOUT", "A-001", "0x0", "00500"),
    record("SCOUT", "A-001", "050", "  500"),
    record("SCOUT", "", "050", "00500"),
    record("SCOUT", "A-001", "050", "005001"),
    "SCOUT\n",
])
def test_invalid_queue_changes_nothing(tools, tmp_path, bad):
    original = record("SCOUT", "A-001", "090", "00500")
    assert boot(tools, tmp_path, original) == 0
    queue = record("SCOUT", "A-001", "010", "00001") + bad
    (tmp_path / "spartan_import.txt").write_text(queue)
    result = run(tools, "import_tool", tmp_path)
    assert result.returncode == 1 and "Invalid record 000002" in result.stdout
    assert (tmp_path / "spartan_import.txt").read_text() == queue
    assert run(tools, "snapshot_tool", tmp_path).returncode == 0
    assert (tmp_path / "spartan_snapshot.txt").read_text() == original


@needs_cobol
def test_missing_database_is_an_error(tools, tmp_path):
    queue = record("SCOUT", "A-001", "090", "00500")
    (tmp_path / "spartan_import.txt").write_text(queue)
    for name in ("import_tool", "snapshot_tool", "audit_tool"):
        assert run(tools, name, tmp_path).returncode == 1, name
    assert (tmp_path / "spartan_import.txt").read_text() == queue


@needs_cobol
@pytest.mark.parametrize("text", [
    None,
    "",
    record("SCOUT", "A-001", "101", "00500"),
    record("SCOUT", "A-001", "090", "00500") + record("RELAY", "A-001", "090", "00500"),
])
def test_failed_cold_boot_leaves_no_database(tools, tmp_path, text):
    if text is not None:
        (tmp_path / "spartan_init.txt").write_text(text)
    assert run(tools, "core", tmp_path).returncode == 1
    assert not list(tmp_path.glob("spartan_tactical.dat*"))


@needs_cobol
def test_physics_handles_every_magnitude(tmp_path):
    core = (ROOT / "spartan_core.cbl").read_text()
    physics = core.split("END PROGRAM SPARTAN-CORE.", 1)[1]
    (tmp_path / "physics.cbl").write_text('''identification division.
program-id. driver.
data division.
working-storage section.
01 integrity pic 9(3).
01 delta-v pic 9(5).
01 magnitude pic 9(3).
01 directive pic x.
procedure division.
    perform varying magnitude from 0 by 1 until magnitude > 998
        move "R" to directive
        perform apply-it
        move "D" to directive
        perform apply-it
    end-perform
    stop run.
apply-it.
    move 50 to integrity
    move 30000 to delta-v
    call "SPARTAN-PHYSICS" using by reference integrity by reference delta-v
        by content directive by content magnitude
    display directive magnitude " " integrity " " delta-v.
end program driver.
''' + physics)
    subprocess.run(["cobc", "-x", "-free", "-o", "physics", "physics.cbl"], cwd=tmp_path, check=True)
    lines = subprocess.run(["./physics"], cwd=tmp_path, check=True, capture_output=True, text=True).stdout.splitlines()
    assert len(lines) == 2 * 999
    for line in lines:
        directive, magnitude = line[0], int(line[1:4])
        integrity, delta_v = map(int, line[4:].split())
        sign, per_unit = (1, 50) if directive == "R" else (-1, 25)
        assert integrity == min(100, max(0, 50 + sign * magnitude)), line
        assert delta_v == min(99999, max(0, 30000 + sign * per_unit * magnitude)), line
