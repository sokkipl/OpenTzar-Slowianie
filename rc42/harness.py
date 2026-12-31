from pathlib import Path
p=Path('Online04/duel.rs')
s=p.read_text()
old='m.game_rules.explored=true;m.game_rules.no_fog=true;'
assert s.count(old)==1
p.write_text(s.replace(old,'m.game_rules.explored=false;m.game_rules.no_fog=false;'))
