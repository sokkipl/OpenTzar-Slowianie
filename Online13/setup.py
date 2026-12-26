from pathlib import Path
import shutil
src=Path('build-editor/src/src')
shutil.copyfile('Online13/replay.rs',src/'replay13.rs')
shutil.copyfile('Online13/verify.rs',src/'bin/verify13.rs')
with (src/'lib.rs').open('a') as f:f.write('\npub mod replay13;\n')
with (src/'gameplay/formation_drill_tests.rs').open('a',encoding='utf8') as f:f.write(Path('Online13/tests.rs').read_text(encoding='utf8'))
with (src/'panel11.rs').open('a',encoding='utf8') as f:f.write(Path('Online13/menu_test.rs').read_text(encoding='utf8'))
