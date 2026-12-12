"""Check the legacy movement suite with and without the public routing mod.

Usage: python compare_movement.py OLD_TEST_BINARY NEW_TEST_BINARY
Run in the local retail data root. Only test binaries that redirect the
gameplay test setup to the current directory should be used here.
"""
import ast
import os
from pathlib import Path
import re
import subprocess
import sys

legacy = "gameplay::movement_tests::a_group_keeps_its_formation_along_one_shifted_path"
def check(binary, enabled):
    result = subprocess.run(
        [str(Path(binary).resolve()), "--include-ignored", "--test-threads=1",
         "gameplay::movement_tests::", "gameplay::ground_move::"],
        env=dict(os.environ, OT_PF_MOD=str(enabled), OT_FORMATIONS=str(enabled)),
        capture_output=True, text=True, timeout=120)
    log = result.stdout + result.stderr
    cases = dict(re.findall(r"^test (\S+) \.\.\. (ok|FAILED)$", log, re.M))
    assert len(cases) == 27 and legacy in cases, log
    failed = [case for case in cases if cases[case] == "FAILED"]
    print(Path(binary).name, "PF", enabled, "original assertions passed", 27-len(failed), "of 27")
    if not enabled:
        assert not failed and result.returncode == 0, log
        return cases, None
    # Without a named formation, smart pathfinding assigns distinct slots
    # around the click. Keep the legacy assertion visible and compare the
    # endpoint of each individual unit against the previous public game.
    assert failed == [legacy] and result.returncode != 0, log
    print("Default individual slot assertion differs with PF enabled:", legacy)
    positions = ast.literal_eval(next(line for line in log.splitlines() if line.startswith("[[")))
    assert len(positions) == 9
    assert {tuple(p) for p in positions} == {(x, y) for x in range(41,44) for y in range(30,33)}
    print("Final positions by unit", positions)
    return cases, positions

if __name__ == "__main__":
    assert len(sys.argv) == 3 and Path("Packs/data.wdt").is_file()
    for flag in (0,1):
        previous = check(sys.argv[1], flag)
        candidate = check(sys.argv[2], flag)
        assert previous == candidate, "Public movement behaviour changed"
    print("Both versions returned matching test outcomes and identical smart routing slots.")
