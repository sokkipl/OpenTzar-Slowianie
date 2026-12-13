# OpenTzar Turbo TEST03

Wersja do porównania na Windows x64. W paczce A to publiczna [WMP-1.6.1](https://github.com/sokkipl/OpenTzar-Slowianie/releases/tag/wmp-public-1-6-1), a B to TEST03. [TEST02](TEST02-PL.md) służy do pomiaru zmian z ostatniej rundy. Wszystkie ulepszenia z TEST02 są też w wariancie B.

## Dlaczego gra się zacinała

Na losowej mapie 512×512 z ziarnem 87 w kroku 17 693, tuż przed 14:45, siódme królestwo szukało miejsc na budynki obronne. W trzech próbach TEST02 sama funkcja oceniająca obronę zajęła 299, 306 i 311 ms. Takie zdarzenie wyczerpuje czas na ponad trzy kolejne porcje symulacji w Turbo.

- SI sprawdza miejsce pod budynek na jednej aktualnej siatce zajętości. Ta siatka obowiązuje tylko do końca danego przeszukania. Gra nadal sprawdza te same pola w tej samej kolejności.
- Gdy istnieje zagrożenie, SI sprawdza wszystkie potrzebne sektory w jednym przejściu po obiektach. Poprzednio mogła przejść po nich do 25 razy.
- Przy szukaniu portu gra raz przygotowuje informację o zajętych polach wybrzeża. Zasady oceny portu pozostały takie same. Pomiar 14:45 dotyczy obrony, więc nie przypisujemy go portom.
- Ławice odczytują stan mapy raz na serię niezależnych prób ruchu. Jeśli kolejne sprawdzenie dotyczy pól, które mogły się zmienić, gra odświeża dane. Kolejność ruchów, losowanie i odnawianie łowisk są zachowane.

Pierwsza wersja poprawki osobno liczyła nakładające się ławice na całej mapie. W próbie 512/42 czas obsługi łowisk wzrósł z około 1,33 do 3,88 s. Zastąpiliśmy tę metodę sprawdzaniem zmienionych pól przed kolejnym odczytem.

## Jak odczytać wyniki

Testy obliczeń gry odbyły się na Linuksie x64, z lokalnymi archiwami WDT i bez wyświetlania obrazu. Minuta gry w Turbo odpowiada sześciu sekundom rzeczywistym. Każdy zmierzony odcinek obejmuje 20 kroków symulacji, na które Turbo ma 100 ms. Krótszy czas obliczeń zostawia więcej miejsca na rysowanie obrazu i reakcje na polecenia. Wzrost FPS na konkretnym komputerze trzeba zmierzyć osobno.

## Co zyskaliśmy względem TEST02

Mediany z trzech przebiegów każdej wersji. Gracz bez rozkazów, pozostałe królestwa sterowane przez SI. Mgła wyłączona, teren odkryty. Na mapach 512×512 włączono ulepszone poruszanie i szyki, na 384×384 oba dodatki wyłączono. Pomiar obejmuje kontrolę stanu gry raz na minutę, bez generowania mapy.

| Mapa i ziarno | Królestwa | Minuty gry | TEST02 | TEST03 | Oszczędność czasu obliczeń |
|---|---:|---:|---:|---:|---:|
| 384×384 / 5 | 8 | 10 | 8,63 s | 6,15 s | 2,49 s (28,8%) |
| 512×512 / 87 | 8 | 15 | 21,24 s | 14,79 s | 6,45 s (30,4%) |
| 512×512 / 42 | 6 | 26 | 43,52 s | 39,11 s | 4,41 s (10,1%) |

Wyniki są zaokrąglone po obliczeniu różnic. Wcześniejszy pomiar wersji publicznej WMP-1.6.1 dla 512/42 wynosił średnio 68,31 s w dwóch próbach. W porównaniu z nim TEST03 potrzebował około 43% mniej czasu. To orientacyjne porównanie różnych serii z różnym zakresem diagnostyki.

| Co mierzyliśmy na 512/87 | TEST02 | TEST03 | Krócej o |
|---|---:|---:|---:|
| Ocena obrony przez SI w kroku 17 693 | 306,43 ms | 15,99 ms | 94,8% |
| Cały odcinek kończący się w 14:45 | 344,44 ms | 45,97 ms | 86,7% |
| Obsługa ławic w ciągu 15 minut gry | 4,805 s | 0,176 s | 96,3% |
| Czas, w którym mieściło się 99% odcinków | 61,89 ms | 30,89 ms | 50,1% |

Powyższe czasy częściowo się pokrywają. Nie sumujemy ich. W trzech przebiegach TEST03 odcinek z 14:45 zajął 46,23, 45,86 i 45,97 ms. W drugim przebiegu wystąpił inny skok do 175,71 ms przy 0:20. W pozostałych dwóch ten sam fragment trwał 8,33 i 8,14 ms. Nie ustaliliśmy przyczyny tego pojedynczego skoku. Na 512/42 przy sześciu królestwach w trzech rozgrywkach TEST03 odpowiednio 0, 2 i 1 z 1560 odcinków przekroczyły 100 ms. Najdłuższy trwał 105,50 ms.

## Co dzieje się po 15. minucie

Dodatkowo rozegraliśmy po jednym [dłuższym meczu 512/87](test03-long.csv) z ośmioma królestwami, odkryciem terenu i wyłączoną mgłą. Obie rozgrywki zakończyły się po 30 minutach gry. Końcowy stan po 36 000 kroków był zgodny, a skrót BLAKE3 wyniósł `6cef3fb5e04034e024669fe2b41f2e0c09f58fdf1878ca0091aa49e4163bad4e`.

| Pomiar | TEST02 | TEST03 | Spadek |
|---|---:|---:|---:|
| Łączny czas obliczeń meczu | 99,85 s | 77,55 s | 22,3% |
| Ocena obrony przez drugie królestwo w kroku 28 621 | 2553,53 ms | 46,00 ms | 98,2% |
| Cały odcinek kończący się w 23:52 | 2640,69 ms | 126,51 ms | 95,2% |
| Najdłuższy odcinek w meczu | 2640,69 ms | 160,42 ms | 93,9% |
| Odcinki dłuższe niż 100 ms z 1800 | 265 | 125 | 52,8% |
| Obliczenia ostatnich 3 minut gry | 21,51 s | 18,91 s | 12,1% |

Pozostaje problem pod koniec dużej bitwy. Żeby w pełni utrzymać Turbo przez trzy minuty gry, potrzeba zmieścić symulację i wyświetlanie w 18 s. TEST03 przekroczył ten czas o 0,91 s jeszcze przed narysowaniem obrazu. W ostatnich trzech minutach pętla obsługi obiektów zajęła około 12,43 s, czyli 65,8% czasu kroków, a ławice tylko 0,08 s. Na koniec w świecie było 5567 obiektów. Obejmuje to również budynki, zasoby i inne elementy mapy.

W dodatkowym przebiegu TEST03 z takim samym stanem końcowym pobraliśmy 1939 próbek procesora w kodzie programu od 27. minuty do końca meczu. Filtr wyboru potencjalnych celów w `combat::candidates` wystąpił w 173 próbkach (8,9%). Przegląda listę wszystkich obiektów dla każdej takiej decyzji. Wyszukiwanie ścieżki wystąpiło w 83 próbkach (4,3%). Te udziały pomagają wybrać następne miejsca do sprawdzenia, ale nie są prognozą przyspieszenia. TEST03 nie zmienia tej części wyboru celów.

## Wpływ ustawień widoczności

W osobnej sesji porównaliśmy [wszystkie cztery kombinacje ustawień](test03-fog.csv) na 512/87 z ośmioma królestwami. Każdy pomiar obejmuje 15 minut gry. Wykonaliśmy po jednym przebiegu każdej wersji dla każdego ustawienia. W każdej parze stan końcowy i odczyty minutowe były zgodne. Czasy w tej tabeli porównujemy wyłącznie w obrębie jednego wiersza. Obciążenie środowiska pomiarowego może się zmieniać.

| Mgła | Odkrycie od początku | TEST02 | TEST03 | Krócej o |
|---|---|---:|---:|---:|
| włączona | nie | 32,44 s | 27,55 s | 15,1% |
| włączona | tak | 37,08 s | 26,26 s | 29,2% |
| wyłączona | nie | 33,81 s | 26,82 s | 20,7% |
| wyłączona | tak | 27,10 s | 18,80 s | 30,6% |

W tej serii odkryta mapa przy wyłączonej mgle miała najkrótszy czas obliczeń, a przycięcie w 14:45 odtworzyliśmy także przy włączonej mgle. Samo ustawienie widoczności nie wyjaśnia zacięcia SI. Liczba wyświetlanych obiektów i obciążenie karty graficznej nie zostały tu zmierzone.

## Sprawdzenie zgodności

W [zestawieniu przebiegów](test03-results.csv) jest osiem konfiguracji na pięciu losowych mapach. Zgadzały się odczyty stanu po każdej minucie, liczba kroków, informacje o graczach, wynik i końcowy skrót BLAKE3 względem TEST02. Dla 128/7 i 192/31 sprawdziliśmy też zapis i odtworzenie w połowie rozgrywki. Stan przywróconej gry porównywano co sekundę z równolegle prowadzonym meczem bez przerwy. W tych dwóch próbach licznik czasu ławic obejmuje również dodatkowe przebiegi kontrolne.

Na oryginalnych danych lokalnych wykonaliśmy 38 testów. Wszystkie przeszły, w tym testy rozmieszczania budynków, obrony, portów, łowisk, zbioru zasobów, ruchu i przechodzenia grupą. Sprawdziliśmy także, czy po zmianach położenia nakładających się ławic, na krawędzi mapy oraz przy niewidocznym na planszy obiekcie gra odczytuje te same pola co po pełnym przeliczeniu.

Zestaw nie zawierał zapisu z mapy „O jeden most za blisko”. Do próby na docelowym komputerze służą skróty 1_PUBLICZNA.cmd i 2_TEST03.cmd. Należy wczytać ten sam zapis, zachować prędkość, kamerę i rozdzielczość oraz porównać po 60 sekund bez rozkazów. Strona 3_WYNIKI.html obliczy średni FPS, najdłuższą klatkę i czas przypadający na symulację oraz renderowanie. Przycisk „Kopiuj wyniki” przygotuje tekst do wklejenia.

## Pakiet A/B na Windows

[Sprawdzenie obu wersji i porównywarki](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49119809463) objęło uruchomienie obu skrótów z kontrolą zasobów, obliczenia raportu, przycisk kopiowania, różne rozmiary map i widoki o szerokości 360 i 1080 pikseli. Obie rozpakowane wersje i archiwum przeszły skan programu Microsoft Defender. Wśród 237 plików każdej wersji różni się wyłącznie OpenTzar.exe. Zestaw nie zawiera archiwów oryginalnego Tzara i nie zmienia kanałów aktualizacji.

Na Windows pominięto test przejścia grupy wspólną ścieżką, który wymagał oryginalnych danych. Przeszedł on w ramach 38 testów lokalnych na Linuksie. Nie mierzyliśmy liczby wyświetlanych klatek na komputerze z Windows ani na słabszej karcie graficznej.

SHA-256 pliku OpenTzar_Turbo_TEST03_AB_Windows_x64.zip wynosi `eceebcbc3c26cebf594ae460e8b9018c45812134afd5ea8f6b312e28610702f7`.

## Materiały techniczne

- [Zmiany silnika](https://github.com/sokkipl/OpenTzar-Slowianie/blob/bf57fb8821614b7d70a0b81c63500477ffb75986/diagnostics/turbo/fish.py)
- [Pomiar TEST02](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49034735438) i [pomiar TEST03](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49035642638) z takimi samymi licznikami czasu
- [Kompilacja testów na lokalne dane](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49035665451)
- [Kompilacja Windows x64](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/49035645648)
