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
