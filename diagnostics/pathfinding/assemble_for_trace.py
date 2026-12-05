"""Assemble the same source with deterministic LF for git apply."""
from pathlib import Path
import sys

repo = Path(__file__).resolve().parents[2]
assembler = repo / 'scripts' / 'assemble_editor_wmp.py'
text = assembler.read_text(encoding='utf-8')
anchor = 'subprocess.run([*args, str(movement / "ground-movement.patch")], cwd=engine, check=True)'
if text.count(anchor) != 1:
    raise RuntimeError("Unexpected assembler")
text = text.replace(anchor, '''
patch = (movement / 'ground-movement.patch').read_bytes().replace(b'\\r\\n', b'\\n')
for row in patch.splitlines():
    if row.startswith(b'--- a/'):
        filename = row.removeprefix(b'--- a/').decode('ascii')
        source = engine / filename
        if not source.resolve().is_relative_to(engine):
            raise RuntimeError(f"Unexpected source outside assembled engine: {filename}")
        content = source.read_bytes()
        normalized = content.replace(b'\\r\\n', b'\\n')
        if content != normalized:
            source.write_bytes(normalized)
normalized_patch = target / 'pathfinding-normalized.patch'
normalized_patch.write_bytes(patch)
subprocess.run([*args, str(normalized_patch)], cwd=engine, check=True)
''')
sys.argv[0] = str(assembler)
exec(compile(text, str(assembler), 'exec'), {'__name__': '__main__', '__file__': str(assembler)})
