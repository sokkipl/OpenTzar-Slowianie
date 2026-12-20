import argparse, hashlib, json, pathlib, re, zipfile
p=argparse.ArgumentParser()
for k in ('zip','tag','version','channel','channel-tag','out'): p.add_argument('--'+k,required=True)
p.add_argument('--previous');a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
base='https://github.com/sokkipl/OpenTzar-Slowianie/releases/download/'
def digest(b):return hashlib.sha256(b).hexdigest()
def valid(n):return not(n.startswith('/') or '\\' in n or ':' in n or any(v in ('','.','..') or v.endswith(('.',' ')) for v in n.split('/')))
assert a.channel in ('TESTOWY','PUBLICZNY')
assert a.channel!='TESTOWY' or a.version.startswith('TEST')
with zipfile.ZipFile(a.zip) as z:
 names=[i.filename for i in z.infolist() if not i.is_dir()]
 assert all(valid(n) for n in names) and len({n.lower() for n in names})==len(names)
 assert 'OpenTzar.exe' in names and '.ot-launcher-manifest.json' not in names
 files={n:digest(z.read(n)) for n in sorted(names)}
 notes=('Kandydat TEST20.1: łowienie ryb, podnoszenie przedmiotów, złoża, zwiadowca, HUD, nazwy AI, przywołanie Leszego i fortyfikacje. Wymaga testów rozgrywki.' if a.version.startswith('TEST20.1') else 'OpenTzar '+a.version+' — wymaga oryginalnej instalacji Tzara.')
 if a.version.startswith('TEST20.3'):notes='Przywrócona oryginalna grafika wyczerpanych złóż złota i kamienia. Poprawione kolory gracza na kasztelu Słowian. Zachowane poprawki TEST20.2. Launcher 0.2 dostępny osobno: skrót na pulpicie i samoaktualizacja.'
 elif a.version.startswith('TEST20.2'):notes='Rybołówstwo, dojenie krów i wyczerpywanie złóż.'
 if a.version=='WMP-1.6.2':notes='Słowianie mają nowy wygląd! Odświeżyliśmy 14 jednostek, od woja plemiennego po Leszego, wilka i dzika. Zobaczcie animacje w ośmiu kierunkach, barwy gracza na tarczach i strojach oraz Oko zwiadowcy i Korzenie Leszego. W launcherze wybierzcie kanał publiczny i sprawdźcie aktualizacje. Potrzebna jest oryginalna instalacja Tzara.'
 if a.version=='WMP-1.6.3':notes='Płynniejsze Turbo na dużych mapach. Szybszy wybór celów, wyszukiwanie miejsc pod budowę, obsługa ławic i ruchu. Zachowano 14 odświeżonych jednostek Słowian, edytor, mody i obsługę starszych kart graficznych. W bardzo dużych bitwach mogą nadal wystąpić spowolnienia. Wymaga oryginalnej instalacji Tzara.'
 if a.version=='WMP-1.6.4':notes='Magia Słowian. Piorun Peruna i Mgła Nawii Wołchwa, Korzenie Leszego oraz Reakcja pogańska Żercy z symbolem solarnym w kolorze gracza. Przywołanie Leszego kosztuje 800 many. Wołchw i mag przywołujący smoka mogą gromadzić manę po wydaniu rozkazu. Wymaga oryginalnej instalacji Tzara.'
 if a.version=='WMP-1.6.5':notes='Łatka do OpenTzar jest dostępna! Korzenie Leszego nie zużywają odnowienia po chybieniu. Przycisk pokazuje czas do kolejnego użycia. Mag Azji może zbierać manę po wydaniu rozkazu przywołania smoka. Wskazane miejsce zostaje nawet po zniknięciu klikniętej jednostki. Sprawdźcie aktualizacje w launcherze na kanale publicznym. Jeśli problem wróci, podeślijcie wersję gry i zapis meczu na Discordzie.'
 if a.version=='WMP-1.7.0':notes='Słowianie 1.0 już dostępni! W launcherze wybierzcie kanał publiczny i sprawdźcie aktualizacje (WMP-1.7.0). Czekają na Was słowiańskie jednostki, budynki, badania i magia, w tym Wieczny Las Leszego. Komputer otrzymał własną strategię gry Słowianami. Dodaliśmy portrety, czytelniejsze zaznaczenie i opisy badań. Gra wymaga oryginalnej instalacji Tzara. Dziękujemy za testy i wsparcie. Razem ożywimy Tzara!'
 if a.version=='WMP-1.7.1':notes='Przywróciliśmy kolejkowanie wojska. Podczas szkolenia kliknij ikonę jednostki, żeby dodać następną. Prawy przycisk myszy wycofuje ostatnią jednostkę wybranego typu. Przy budowie i badaniach zostaje przycisk anulowania. Aktualizacja na kanale publicznym w launcherze.'
 if a.version=='WMP-1.7.2':notes='Słowianie w OpenTzar WMP-1.7.2. Piechota ma wyraźniejsze stroje i wyposażenie, a portrety pokazują je także po zaznaczeniu. Poprawiliśmy kontury wieśniaka i wybranych budynków oraz skalowanie magów. Podczas przywołania mag zmienia kolor na czerwony. Tak samo zachowuje się Leszy, gdy sadzi drzewo. Wprowadziliśmy też poprawki obsługi Turbo, cen i zbierania jajek. Aktualizację znajdziecie w launcherze na kanale publicznym. Gra wymaga własnej instalacji Tzara.'
 if a.version=='WMP-1.7.3':notes='**Co zmienia łatka 1.7.3?**\n\n• Tylko rekrutacja tworzy kolejkę. W czasie badania widzisz jedynie łapkę STOP. Anulowanie zwraca wpłacone surowce.\n• Zablokowaliśmy powielanie badań w kilku budynkach tego samego gracza.\n• Rozkaz ataku z Shiftem uwzględnia kolejność wskazanych celów.\n• Kury i kruki nie są już zaliczane do wojska. Żerca SI sprawdza, czy pobliskie oddziały skorzystają z Obrzędu wojennego.\n• Chłopi automatycznie zbierają jajka własnych kur w promieniu 8 pól.\n• Poprawiliśmy opisy Mgły Nawii, Ostrzału salwowego i Hartowanych grotów. Badanie Święty Gaj odblokowuje budynek Święty Las.\n• Poprawiliśmy nazwy badań, komunikaty czarów, tłumaczenia Słowian i polskie napisy w edytorze map.\n\nW launcherze wybierzcie kanał publiczny i sprawdźcie aktualizacje. Gra wymaga oryginalnej instalacji Tzara.'
 if a.version=='WMP-1.7.4':notes='**Co zmienia łatka 1.7.4?**\n\n• Słowianie dostali 25 portretów. Barwy strojów i wyposażenia zmieniają się wraz z kolorem gracza. Poprawiliśmy też tarcze i płaszcze jazdy, proporcje zwiadowcy, wołchwa i żercy oraz ruch karawany.\n• Każdy ruch wyłącza Oko zwiadowcy. Po 10 sekundach postoju można je włączyć ponownie.\n• Magowie wszystkich nacji w spoczynku gromadzą do 100 many. Po wydaniu rozkazu droższego przywołania zbierają resztę. Kilku wołchwów może wspólnie rzucić Piorun Peruna. Reakcja pogańska ma zasięg 8 pól.\n• Drzewa można zaznaczyć kliknięciem w koronę. Drewno po Leszym ma własną nazwę i ikonę.\n• Dodaliśmy cienie słowiańskich budynków i przyspieszyliśmy animację ognia. Poprawiliśmy czytelność białego tekstu, usunęliśmy ciemne tło opisów i uzupełniliśmy opis Umocnień.\n\nW launcherze wybierzcie kanał publiczny i sprawdźcie aktualizacje. Przed wspólną grą zaktualizujcie grę do tej samej wersji. Potrzebna jest oryginalna instalacja Tzara.'
 m=dict(version=a.version,channel=a.channel,mod_switches='opentzar-mod-switches.json' in names,full_url=base+a.tag+'/'+pathlib.Path(a.zip).name,full_sha256=digest(pathlib.Path(a.zip).read_bytes()),files=files,notes=notes)
 if a.previous and pathlib.Path(a.previous).is_file():
  old=json.loads(pathlib.Path(a.previous).read_text(encoding='utf-8-sig'))
  if old.get('channel')==a.channel and old['version']!=a.version:
   name='delta-'+re.sub(r'[^A-Za-z0-9._-]','_',old['version'])+'-to-'+re.sub(r'[^A-Za-z0-9._-]','_',a.version)+'-'+m['full_sha256'][:12]+'.zip'
   d=out/name
   with zipfile.ZipFile(d,'w',zipfile.ZIP_DEFLATED) as dz:
    for n,h in files.items():
     if old['files'].get(n)!=h:dz.writestr(n,z.read(n))
   if d.stat().st_size<pathlib.Path(a.zip).stat().st_size:m.update(delta_from=old['version'],delta_url=base+a.channel_tag+'/'+name,delta_sha256=digest(d.read_bytes()))
   else:d.unlink()
 (out/'update.json').write_text(json.dumps(m,ensure_ascii=False,indent=2),encoding='utf-8')
