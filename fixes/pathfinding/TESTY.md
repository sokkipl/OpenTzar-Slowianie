# Ruch grupowy na WMP-1

Bazą jest silnik WMP-1 z gałęzi `test/wmp-compat-01` w commicie `97487bae1ca9a88141dc3055e57f99ae0317a231`. Testy wywołują rozkaz gry i wykonują kolejne ticki symulacji na oryginalnych danych. Scenariusze startują na nowo dla każdego wariantu.

## Odtworzenie

1. W katalogu repozytorium wykonaj `python scripts/assemble_editor_wmp.py przed --pathfinding-baseline` i `python scripts/assemble_editor_wmp.py po`.
2. W katalogach `przed` i `po` udostępnij lokalny katalog `Packs` z własnej instalacji. Ustaw `OT_WMP_TEST_MAP` na pełną ścieżkę do `mapka-testowa-9-WIESNIAKOW-B.wmp`, a `OT_PATH_TRACE` na `1`.
3. Wykonaj poniższe polecenia w `przed/src` oraz w `po/src`. Pierwsze sprawdza wieśniaków, zapis WMP i trzy kolejne rekrutacje. Drugie sprawdza 40 piechurów. Trzecie uruchamia istniejące testy ruchu silnika.

```sh
cargo test --locked --no-default-features --lib villagers_regression -- --ignored --nocapture
cargo test --locked --no-default-features --lib forty_footmen_fixed_click -- --ignored --nocapture
cargo test --locked --no-default-features --lib gameplay::movement_tests -- --ignored
```

## Kryteria

Trzech wieśniaków startuje na polach (18,19), (18,20), (18,21). Jeden rozkaz kontekstowy wskazuje (34,20). Las wypełnia prostokąt x=24..27, y=17..23. W scenariuszu przejścia bariera zajmuje x=23..28 na całej wysokości mapy poza wierszem y=20. Test sprawdza pierwszą trasę pod kątem wejścia na drzewo i ścięcia narożnika, trzy osobne pola końcowe i zakończenie rozkazu. Na pustym polu mierzy maksymalną odległość między wieśniakami w trakcie całego marszu.

Test armii używa mapy losowej 128×128 z ziarnem 7. W obu wersjach wybiera te same 40 wolnych pól wokół (70,75), w tej samej kolejności, i wydaje jeden rozkaz na (120,10). Wynik jest liczony przy zakończeniu ruchu każdego żołnierza. Koszt obejmuje wydanie rozkazu i cztery pierwsze ticki po nim. Mediana pochodzi z siedmiu prób na kopiach tego samego stanu. To pomiar procesora w teście silnika bez renderera.

## Wyniki z 4 grudnia 2026

Linux x64, Rust 1.100.1, profil testowy, archiwa WDT. Rozkaz kontekstowy i ruch wykonano w symulacji silnika. Warstwę myszy i widok Windows sprawdzono wyłącznie w kodzie.

| Próba | WMP-1 | Gałąź ruchu |
|---|---|---|
| Trzech wieśniaków, las | NIE OK. Pierwsza trasa jednostki 2 ścina róg, jednostki 3 wchodzi na drzewo (24,17) | OK. Trzy prawidłowe pierwsze trasy i trzy osobne cele |
| Puste pole | OK. Rozstaw maksymalny 2 pola | OK. Rozstaw maksymalny 2 pola |
| Przejście szerokie na pole | NIE OK. Dochodzi 2/3 | OK. Dochodzi 3/3 |
| Trzy jednostki stojące w przejściu | NIE OK. Dwie początkowe trasy wchodzą w ścianę | OK. Rozkaz wygasa przed blokadą |
| Odcięty cel, STOP i zmiana celu w marszu | OK | OK |
| Trzy rekrutacje w jednym zamku | OK. Przyjęto i ukończono wszystkie | OK. Przyjęto i ukończono wszystkie |
| Trójka z gotowej mapy dziewięciu wieśniaków | OK | OK |
| Losowa mapa, 40 piechurów | NIE OK. 13/40 | NIE OK. 32/40 |
| Koszt kliknięcia i czterech ticków, dwie serie po siedem prób | Mediany 4,66 i 4,58 ms | NIE OK. Mediany 9,02 i 13,00 ms |
| Jedenaście istniejących testów ruchu | NIEWYKONANO w tym porównaniu | OK. 11/11 |
| Walka z pierwszą linią i test na Windows | NIEWYKONANO | NIEWYKONANO |

Jednostki dostają z interfejsu ten sam rozkaz. W WMP-1 funkcja `issue` tworzy grupę, a `group_path` przesuwa trasę środka grupy o pozycję jednostki. Przesunięte węzły mogą wypaść w lesie. W pierwszym ticku testu jednostka 3 dostała krok (23,18) → (24,17), chociaż (24,17) już było drzewem. Wykonawca `begin` sprawdza zajętość kolejnego kroku dopiero przy jego podejmowaniu. Gałąź wyznacza osiągalne pola wokół kliknięcia, wykorzystuje wspólne odległości od celu do planowania początkowych odcinków, a końcowe odcinki i zmiany trasy wyznacza dla każdej jednostki.

W próbie armii ośmiu żołnierzy kończy rozkaz w wierszach 32–33. Żołnierz 526 w ticku 1620 stoi na (116,33), a jego cel to (119,13). Na statycznej mapie pozostaje 26 kroków. Po uwzględnieniu zajętości wyszukiwanie zwraca brak trasy. Pierwsze zajęte pole na statycznej trasie to (117,33), zajęte przez sojusznika 540 z tym samym rozkazem. Po sześciu ponowieniach rozkaz wygasa. Dla żołnierza 545 pierwsze zajęte pole należy do jednostki 452 właściciela 10, wykonującej atak. Test pokazuje jednoczesną obecność sojuszniczej kolejki i walczącej jednostki.

## Checklista do próby wizualnej po zaliczeniu armii

- Jedno kliknięcie za lasem, potem na pustym polu. Obserwuj pierwszą zmianę kierunku i rozstaw trzech wieśniaków.
- Wyślij trójkę przez wąskie przejście. Za przejściem policz jednostki i wolne pola między nimi.
- Podczas marszu wydaj STOP, potem wskaż nowy cel. W zamku zamów trzech wieśniaków pod rząd.

## Kolejna próba ruchu na tej samej bazie

Jednostka zachowuje trasę, gdy następne pole zajmuje maszerujący członek grupy. Przy wzajemnej blokadzie może zrobić krok w bok, jeśli oba kroki są legalne. Po wyczerpaniu prób dojścia do przydzielonego miejsca jednorazowe wyszukanie sprawdza wolne, niezarezerwowane pola w odległości do dwóch pól od tego miejsca. Przy pierwszym przydziale pól pierwszeństwo mają miejsca w promieniu grupy od kliknięcia.

| Próba | WMP-1 | Obecna gałąź |
|---|---|---|
| Trzech wieśniaków za lasem | NIE OK | OK, wszystkie pierwsze trasy bez wejścia na drzewo i bez cięcia narożników |
| Puste pole poziomo i po dwóch przekątnych | OK | OK, maksymalny rozstaw 2 pola we wszystkich trzech próbach |
| Przejście szerokości jednego pola | NIE OK, dochodzi 2/3 | OK, dochodzi 3/3 |
| Trzy jednostki stojące w przejściu | NIE OK, pierwsza trasa prowadzi przez blokadę terenu | OK, zatrzymują się na (23,20), (22,20), (21,21) |
| Odcięty cel, STOP, zmiana rozkazu | OK | OK |
| Trzy kolejne rekrutacje, trzech wieśniaków z gotowej WMP | OK | OK |
| Jeden rozkaz dla 40 piechurów, mapa 128, ziarno 7 | NIE OK, 13/40 | OK, 40/40 na osobnych polach |
| Dwa rozkazy, mapa 128, ziarno 7 | NIE OK, 22/40 i 8/40 | OK, dwa razy 40/40 |
| Dwa rozkazy, mapa 256, ziarno 8 | NIE OK, 33/40 i 29/40 | OK, dwa razy 40/40 |
| Dwa rozkazy, mapa 256, ziarno 9 | NIE OK, 16/40 i 20/40 | OK, dwa razy 40/40 |
| Koszt symulacji na mapie 128 z ziarnem 7 | 0,257 ms/tick | NIE OK, 0,306 ms/tick (+19%) |
| Walka z pierwszą linią i próba Windows x64 | NIEWYKONANO | NIEWYKONANO |

Dodatkowy test `two_exact_army_orders` uruchamia się tak samo jak `forty_footmen_fixed_click`. Oba silniki dostają te same mapy, początkowe rozmieszczenie i rozkazy. Drugi marsz zaczyna się w pozycjach wynikających z pierwszego. Test zapamiętuje przydzielone pole przed wygaśnięciem rozkazu. Wymaga dotarcia dokładnie na to pole i odległości do siedmiu pól od kliknięcia dla grupy 40. Odczyt w chwili zakończenia pozwala odróżnić ruch z rozkazu od późniejszej aktywności jednostki.

Pomiar czasu obejmuje 2000 ticków, również po zakończeniu rozkazu. W zwykłym profilu testowym (pełne kontrole spójności w każdym ticku) mediany z trzech przebiegów wyniosły 1,131 ms/tick przed zmianą i 1,214 po zmianie. W drugim pomiarze zastosowano na obu kopiach zwykłą ścieżkę odświeżania siatki gry. W tym celu wyłączono wyłącznie dwa bloki warunkowe testu w `movement::refresh` (kopia regionów i dwie asercje porównujące pełną odbudowę). Siedem naprzemiennych par, bez renderera i bez wypisywania śladu. Mediana średnich czasów ticka wyniosła 0,257 i 0,306 ms. Mediany dla wydania rozkazu i pierwszych czterech ticków wyniosły 1,466 i 1,690 ms. Są to czasy rzeczywiste symulacji na Linux x64. W obu wersjach log potwierdza identyczny zestaw pozycji początkowych.
