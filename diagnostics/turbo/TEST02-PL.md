# OpenTzar Turbo TEST02 • wyniki testów z 12 grudnia 2026

Wariant roboczy dla Windows x64. Kanał publiczny i launcher pozostają bez zmian. Punktem odniesienia jest [WMP-1.6.1](https://github.com/sokkipl/OpenTzar-Slowianie/releases/tag/wmp-public-1-6-1).

## Co zajmowało najwięcej czasu

Na mapie 512×512 o ziarnie 42 z sześcioma królestwami udział pętli obsługi obiektów wzrósł z ok. 40% czasu kroków w pierwszych pięciu minutach do ok. 69% w ostatnich trzech. W końcówce bezpośrednio na decyzje w funkcji AI think przypadało 11%, na przygotowanie siatki ruchu 8%, a na widoczność i aktualizację pni 1,2%. Obsługa obiektów zawiera też część kodu SI i ruchu. Podane kategorie opisują miejsca w kodzie i nie wyznaczają całkowitego kosztu każdej mechaniki.

Przy Turbo minuta czasu gry powinna zająć 6 sekund rzeczywistych. W ostatnich trzech minutach rozgrywki sama symulacja WMP-1.6.1 pochłaniała średnio 16,32 s z 18 s, a TEST02 potrzebował 10,46 s. Rysowanie obrazu, wejście gracza i synchronizacja okna mogą wprowadzać dalsze opóźnienia.

## Co się zmieniło

- Silnik jest kompilowany z poziomem optymalizacji 3. Zależności zachowują poprzednie ustawienia.
- Gdy żołnierz SI wchodzi na nową komórkę, sprawdza jednym przejściem, czy w okolicy 3×3 występuje przedmiot do zebrania. Jeśli jest, zachowuje dotychczasową kolejność podnoszenia i ponawia kontrolę przy kolejnych polach.
- Podczas szukania wolnego pola wieśniak sprawdza właściciela i odległość przed oceną zajętości. Tworzy jedną listę rezerwacji dla konkretnego wyszukania. Kolejność rozstrzygania konfliktów pozostała taka sama. Lista wygasa po wyszukaniu.
- Kontrole celu zbiorów, dojenia, połowów i handlu sprawdzają typ polecenia i jego adresata bez budowania obiektu polecenia do każdego porównania.

[Zmiany w kodzie](https://github.com/sokkipl/OpenTzar-Slowianie/blob/8c23374cbcc0544a31ccbaadc18b963cd6d968df/diagnostics/turbo/late.py) i [kompilacja Windows](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49023722098).

## Pomiary

Pomiar symulacji na Linuksie x64, bez renderowania, na lokalnych archiwach WDT. Przygotowanie mapy pominięto. Łączny czas zawiera odczyt stanu do kontroli raz na minutę. [Surowe czasy poszczególnych minut](late_minutes.csv) obejmują sam przebieg minut. Każda próba zaczynała się od nowej gry. Gracz bez rozkazów, pięciu rywali SI, brak mgły, mapa odkryta od początku, ulepszone poruszanie i szyki włączone. Kolejność prób była odwrócona w drugiej serii.

| Wariant | Seria A | Seria B | Średnia |
|---|---:|---:|---:|
| [WMP-1.6.1](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49000826753) | 67,79 s | 68,83 s | 68,31 s |
| [Sama zmiana kompilacji](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49000976823) | 48,68 s | 48,14 s | 48,41 s |
| [TEST02](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49023606181) | 43,72 s | 43,80 s | 43,76 s |

Wszystkie sześć prób zakończyło się po 31 200 krokach w 26. minucie, przy 836 jednostkach. Stan po każdej minucie był zgodny. BLAKE3 końcowego stanu wynosił `341349b4a9f7de9b07ac7c492a3d576cc093aa087c5db7a78fdd2fc7f88188d8`.

36% krótszy czas obliczeń dotyczy tego scenariusza. Liczba FPS na komputerze gracza, rzeczywiste opóźnienia w oknie gry i wynik na mapie „O jeden most za blisko” wymagają osobnego pomiaru.

## Dodatkowe mapy i konfiguracje

[Skrypt porównawczy](check_late.py) przeprowadził siedem par prób na oryginalnych danych. Wyniki w sekundach, po jednym pomiarze każdego wariantu. W każdej parze zgadzały się kroki, stan po kolejnych minutach, końcowa suma BLAKE3 i wynik rozgrywki. W dwóch pierwszych scenariuszach drugi przebieg zapisano i odtworzono w połowie testu. Stan porównano po każdej sekundzie gry.

| Rozmiar i ziarno | Królestwa | Minuty | Mgła | Odkrycie | Poruszanie i szyki | WMP-1.6.1 | TEST02 |
|---|---:|---:|---|---|---|---:|---:|
| 128 / 7 | 3 | 4 | tak | nie | oba wyłączone | 0,78 | 0,62 |
| 192 / 31 | 4 | 5 | tak | tak | tylko poruszanie | 1,66 | 1,43 |
| 256 / 117 | 6 | 6 | nie | nie | oba włączone | 3,46 | 2,85 |
| 384 / 5 | 8 | 10 | nie | tak | oba wyłączone | 12,17 | 8,87 |
| 512 / 87 | 8 | 15 | nie | tak | oba włączone | 29,40 | 21,53 |
| 512 / 42 | 6 | 26 | nie | tak | oba wyłączone | 62,54 | 39,82 |
| 512 / 42 | 6 | 26 | nie | tak | tylko poruszanie | 68,52 | 43,64 |

Każdy wiersz porównuje wersje przy identycznych ustawieniach. Zmiana modów może zmienić przebieg meczu, dlatego różnice między wierszami nie są miarą kosztu samych modów.

## Zacięcia i koszt łowisk

[Próba z podziałem obliczeń](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49024370311) mierzyła po 20 kroków w wywołaniu symulacji na 100 ms czasu wejściowego. Te odcinki nie odpowiadają pojedynczym klatkom gry. W próbie 512/42 dwa z 1560 odcinków przekroczyły 100 ms, najdłuższy trwał 111 ms. Na mapie 512/87 powtarzał się znacznie większy skok.

| Mapa | Liczba królestw | Udział aktualizacji łowisk w czasie kroków |
|---|---:|---:|
| 384 / 5 | 8 | 25,5% |
| 512 / 87 | 8 | 23,5% |
| 512 / 42 | 6 | 3,2% |

Aktualizacja łowisk wywołuje funkcję `movement::cells_now` przy sprawdzaniu zajętości terenu. Funkcja tworzy bieżącą siatkę całej mapy, choć sprawdzenie dotyczy niewielkiego obszaru. Optymalizacja tego fragmentu wymaga zachowania kolejności ruchu łowisk i zmian zajętości między kolejnymi testami. Nie zmieniano tych reguł w TEST02.

W trzech przebiegach na mapie 512/87 odcinek kończący się na kroku 17 700 trwał 350, 336 i 354 ms. W [dokładniejszym pomiarze](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49024983411) krok 17 693 zawierał 312 ms w funkcji `ai::think::watch`. To osobny problem względem regularnego kosztu łowisk.

## Weryfikacja zestawu Windows

[Sprawdzenie obu wersji i porównywarki](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49025152555). Z 237 plików gry różni się wyłącznie OpenTzar.exe. Sprawdzono skróty w trybie kontroli zasobów, bez rozgrywania meczu Windows. Przeglądarka Chrome poprawnie rozpoznała różne rozmiary map, zgodne wyniki i zmianę z 30 na 40 FPS w danych kontrolnych. Sprawdzono widok 360 i 1080 pikseli. Oba rozpakowane foldery i końcowy ZIP przeszły skan Defendera.

W automatycznych testach Windows pominięto test indywidualnych miejsc w szyku wymagający zainstalowanych archiwów gry. Testy rozgrywki na oryginalnych danych odbyły się lokalnie na Linuksie.

SHA-256 paczki porównawczej `ef9cd75d18a7abda16cfb93a600f8f9d309f310159d21a28eff6fd8afd265a17`.

## Zlokalizowane zacięcie SI

[Pomiar zdarzeń SI](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49025254147) wskazał siódme królestwo w kroku 17 693. Wywołanie `Player::look` w fazie 4 zajęło 313,609 ms z 352,833 ms badanego odcinka. Ta faza prowadzi do `Player::special`, gdzie SI ocenia zasoby, flotę i obronę, w tym wieże. Pomiar nie rozdziela tych podfunkcji. TEST02 nadal wykazuje ten skok. Próba dotyczy mapy 512/87 z ośmioma królestwami i nie pozwala przypisać tej samej przyczyny innej mapie.
