"""A stand-alone executable to put next to OpenTzar.exe in a test copy."""
from pathlib import Path
import hashlib
import sys
import zipfile

src,exe,out=map(Path,sys.argv[1:])
here=Path(__file__).resolve().parent
data=exe.read_bytes()
exe_name="OpenTzar_SI_SLOWIAN_TEST02.exe"
assert data[:2]==b"MZ"
for needle in (b"SlavsAdvanced",b"sl_perun",b"sl_reaction",b"ot_formation_drill",b"OT_PF_MOD"):
    # The embedded script and runtime must actually be present in the new exe.
    assert needle in data,needle
assert (src/"LICENSE").is_file()
readme="""OPENTZAR WMP-1.6 / SI SŁOWIAN TEST02 — prywatny test Windows x64

Rozpakuj ZIP obok OpenTzar.exe w kopii folderu gry WMP-1.6.
Uruchom START_SI_SLOWIAN_TEST02.cmd. Nie potrzeba PowerShella ani kompilacji.
Zacznij nową zwykłą potyczkę z komputerem Słowianami i domyślną SI.
Inny tryb AI, specjalny DM i kampanie zachowują poprzednie zachowanie.

Na Łatwym Chram i Kąciny pojawiają się później po pierwszej armii i zapasie
surowców. Na Normalnym rozwój jest wcześniejszy i dochodzi Leszy; na Trudnym
wcześniejszy rozwój, więcej jednostek i dodatkowa Reakcja pogańska.
Progi oznaczają najwcześniejszy moment; budowa nadal zależy od sytuacji i kosztów.
Sprawdź: koszary i armia jak poprzednio; Chram Welesa, Kąciny, Kapliczka, Wołchw
i Kapłan; w walce sprawdź Piorun, a na Trudnym także próbę Reakcji pogańskiej.
Nie zawiera oryginalnego Tzara i nie zmienia wersji publicznej.

Źródła: https://github.com/sokkipl/OpenTzar-Slowianie/tree/dev/slavic-ai-test02
Kroki kompilacji: .github/workflows/slavic-ai-test02.yml.
"""
cmd=(here/"START_SI_SLOWIAN_TEST02.cmd").read_bytes().replace(b"\r\n",b"\n").replace(b"\n",b"\r\n")
with zipfile.ZipFile(out,"w",zipfile.ZIP_DEFLATED,compresslevel=5) as z:
    z.writestr(exe_name,data)
    z.writestr("START_SI_SLOWIAN_TEST02.cmd",cmd)
    z.writestr("CZYTAJ.txt",readme)
    z.writestr("LICENSE-GPL-3.0.txt",(src/"LICENSE").read_bytes())
    z.writestr("SHA256.txt",hashlib.sha256(data).hexdigest()+"  "+exe_name+"\n")
with zipfile.ZipFile(out) as z:
    assert z.testzip() is None
