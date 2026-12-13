# WMP-1.6.3 • wyniki przed publikacją

Aktualizacja silnika dla publicznej WMP-1.6.2. W archiwum zmienia się wyłącznie OpenTzar.exe. Zestaw zachowuje 14 odświeżonych jednostek Słowian, obsługę edytora, mody i obsługę Legacy. Wymaga oryginalnej instalacji Tzara. Launcher 0.19 i kanał testowy pozostają bez zmian.

## Co się zmienia

- Podczas szukania miejsca pod budynek SI korzysta z jednej aktualnej siatki na przebieg wyszukiwania. Przy sprawdzaniu zagrożeń analizuje sąsiednie sektory jednym przejściem. Porty wykorzystują maskę zajętości przez czas pojedynczego przeszukania wybrzeża.
- Ławice aktualizują informacje o zajętości, gdy kolejna próba ruchu dotyczy miejsca, które mogło się zmienić.
- Przy wyborze celów SI zbiera kandydatów dla zagrożonych obszarów raz na decyzję, zachowując kolejność sektorów, nakładające się obszary i zasady rozstrzygania remisów. Gra pomija dalekie jednostki przed sprawdzeniem ich stanu. Budynki nadal uwzględniają pełny rozmiar.
- Podczas jednego przejścia po poruszających się obiektach gra raz na klasę odczytuje warstwę ruchu. Optymalizacja kompilatora obejmuje silnik. Uwzględniono także poprawki z TEST02 dotyczące zbiorów, zajętości pól, dojenia i podnoszenia przedmiotów.

## Pomiary

Po jednej próbie każdej wersji dla każdego wiersza, na Linuksie x64 z lokalnymi danymi WDT. Pomiar obejmuje symulację z odczytem stanu co minutę, bez generowania mapy, grafiki i pomiaru FPS. Mapa losowa, poziom normalny, jedno królestwo bez rozkazów, resztą kieruje SI. Wiersze pokazują porównania przy tych samych ustawieniach. Skrót „ruch” oznacza ulepszone poruszanie, a „oba” oznacza również szyki. Ostatnia kolumna liczy odcinki 20 kroków, które zajęły więcej niż 100 ms. Każda minuta gry ma 60 takich odcinków.

| Bok / ziarno | Królestwa | Min gry | Mgła | Odkrycie | Mody | 1.6.2 (s) | 1.6.3 (s) | Zysk (s) | Ponad 100 ms |
|---|---:|---:|---|---|---|---:|---:|---:|---:|
| 128 / 7 | 3 | 4 | tak | nie | wył. | 0,74 | 0,67 | 0,06 | 0 → 0 |
| 192 / 31 | 4 | 5 | tak | tak | ruch | 1,91 | 1,40 | 0,50 | 0 → 0 |
| 256 / 117 | 6 | 6 | nie | nie | oba | 3,78 | 2,66 | 1,12 | 0 → 0 |
| 384 / 5 | 8 | 10 | nie | tak | wył. | 12,40 | 7,22 | 5,18 | 0 → 0 |
| 512 / 87 | 8 | 30 | nie | tak | oba | 170,91 | 88,51 | 82,39 | 712 → 222 |
| 512 / 42 | 6 | 26 | nie | tak | oba | 75,35 | 45,42 | 29,93 | 120 → 4 |
| 512 / 42 | 6 | 26 | nie | tak | wył. | 65,20 | 40,35 | 24,85 | 82 → 5 |
| 512 / 87 | 8 | 15 | tak | nie | oba | 38,23 | 24,09 | 14,14 | 7 → 1 |
| 512 / 87 | 8 | 15 | nie | nie | oba | 38,95 | 24,86 | 14,09 | 8 → 1 |
| 512 / 87 | 8 | 15 | tak | tak | oba | 39,89 | 23,96 | 15,94 | 10 → 0 |

Na mapie 512/87 z ośmioma królestwami, bez mgły i z odkryciem, odcinek przy 14:45 spadł z 458 do 50 ms, a przy 23:52 z 3519 do 126 ms. Ten drugi odcinek obejmował ocenę obrony przez drugie królestwo. Ostatnie trzy minuty wymagały 20,44 s obliczeń zamiast 35,14 s. Pełne Turbo ma na to 18 s, więc w zaawansowanej rozgrywce wciąż mogą wystąpić spowolnienia. Nie dysponowaliśmy zapisem z mapy „O jeden most za blisko”. Wyniki nie opisują FPS na komputerze gracza.

## Zgodność i testy

W każdej parze zgadzały się odczyty po kolejnych minutach, liczba kroków, gracze, wynik i skrót stanu końcowego. W dwóch najmniejszych scenariuszach przeprowadzono dodatkowo kontrolę zapisu i odtworzenia w połowie rozgrywki z porównaniem co sekundę. [Dane z pomiarów](results.csv) i [skrypt](compare163.py).

Na oryginalnych danych lokalnych przeszło 71 testów. Wstępną serię dla mapy 512 o ziarnie 42 z aktywnymi modami w wersji 1.6.2 rozpoczęliśmy podczas krótkiego dodatkowego testu. To mogło zwiększyć jej zmierzony czas. Początkowo jeden test zakładał na stałe +600% premii pikiniera wobec konnicy. W lokalnym BONUS.INI obowiązuje +450%. Test odczytuje teraz wartość wprost z danych i niezależnie wylicza wynik. Zmiana dotyczy tylko testu. W [osobnej próbie diagnostycznej](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49132364183) na 512/87 w ciągu 30 minut porównano co najmniej 150001 list kandydatów i 36397 rozstrzygnięć dla obszarów SI z poprzednim algorytmem. Nie stwierdzono różnic.

- [Baza WMP-1.6.2](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49131476312)
- [Próby WMP-1.6.3](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49131434297)
- [Testy z lokalnym katalogiem](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49132012594)
- [Windows x64, testy i skan](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49131434321)

## Aktualizacja i powrót

W launcherze wybierz kanał publiczny i sprawdź aktualizacje. Zamknij grę przed instalacją. Po instalacji z WMP-1.6.2 do poprzedniego wydania można wrócić przez Ustawienia → Przywróć poprzednią wersję. Oryginalna instalacja Tzara i zapisy pozostają oddzielone od plików aktualizacji.

SHA-256 pełnego ZIP WMP-1.6.3 wynosi `a94c1c63f5249d8c4190e742c3f35c90a6a3cf24756ae0bd3b6253e463683f85`.
