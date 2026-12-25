"""Generate an isolated arena binary source in a separate, assembled WMP-1.7.6 source tree."""
from pathlib import Path
import hashlib,sys
root=Path(sys.argv[1]).resolve()
src=root/'src/bin/retzar-arena.rs'
original=src.read_bytes().replace(b'\r\n',b'\n')
if hashlib.sha256(original).hexdigest()!='a3ba1f7f28221730b578eb54c63a55456b7bcb12c8949ae967e712a44b99299a':
    raise SystemExit('Inna wersja retzar-arena.rs. Nie zmieniono pliku.')
original=original.decode()
marker='    let args: Vec<String> = std::env::args().skip(1).collect();'
assert original.count(marker)==1
addition='''
    if args.first().is_some_and(|arg| arg == "--online-test") {
        if args.len() != 3 { return Err("expected seed and player count".into()); }
        return online_test(args[1].parse()?, args[2].parse()?);
    }'''
adapter=Path(__file__).with_name('arena_online.rs').read_text(encoding='utf8')
out=src.with_name('ot-online-test.rs')
if out.exists(): raise SystemExit('Plik ot-online-test.rs już istnieje.')
with out.open('x',encoding='utf8',newline='\n') as f:
    f.write(original.replace(marker,marker+addition)+'\n'+adapter)
print(out)
