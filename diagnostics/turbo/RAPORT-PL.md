# OpenTzar WMP-1.6.1 i Launcher 0.19

12 grudnia 2026 • Windows x64 • kanał PUBLICZNY

## Co spowalniało Turbo

W starszym zapisie diagnostycznym gracza średnia ważona czasem wynosiła około 58 FPS przy normalnym tempie i 12 FPS przy Turbo. W ostatniej serii Turbo spadła do 7,5 FPS. Czas symulacji wzrósł z około 6% do 49% łącznego czasu klatek. To pomiar wcześniejszej wersji diagnostycznej, sprzed bieżącego wydania. Osobny log ze słabego sprzętu pokazywał też bardzo duży koszt rysowania sceny. Oba ograniczenia mogą występować jednocześnie.

1. W ciągu sekundy Turbo zleca 200 kroków symulacji zamiast 20. Widoczność odświeża się wtedy do 40 razy zamiast 4. Nawet przy pełnym odkryciu terenu i wyłączonej mgle silnik liczył pola widzenia, po czym zastępował wynik odkrytym obszarem.
2. Gra odtwarzała tło minimapy z całej siatki i aktualizowała część zasobów graficznych mimo identycznego wyniku.
3. Ruch jednostek wymagał częstych alokacji pamięci na siatkę. Na mapie 512×512 sama tablica czterobajtowych pól zajmuje 1 MiB.
4. Publiczna gra WMP-1.6 i launcher 0.18 nie miały pełnego zestawu poprawek Legacy ani ręcznego wyboru renderera.

## Poprawki

- Przy wyłączonej mgle silnik sprawdza faktyczne odkrycie całej mapy. Zachowuje źródła widoczności, pamięć budynków, pnie i zmiany dyplomacji. Częściowe odkrycie nadal wymaga zwykłego przeliczenia.
- Silnik wykorzystuje ponownie pamięć siatki ruchu i obrysów obiektów. Tempo gry i reguły ruchu pozostają bez zmian.
- Gra przechowuje tło odkrytej minimapy i odświeża je po wyczerpaniu złóż. Znaczniki i zaznaczenia nadal się zmieniają. Ograniczono zbędne aktualizacje mgły, widoczności i panelu gry.
- Przeniesiono poprawki z prób Legacy dotyczące wyboru urządzenia, tekstur, kompilacji grafiki, brzegów wody, bloków scenerii i wysyłania identycznych obrazów. Obie biblioteki ANGLE mają sprawdzone sumy SHA-256. Dodatkowe logowanie FPS jest wyłączone domyślnie. Zmienna OT_FPS_DIAG=1 włącza zapis FPS_TEST3_RENDER.log w katalogu roboczym gry.
- Przy braku opcjonalnego panelu SCREEN 1024 lub złych wymiarach gra używa zweryfikowanego panelu 800×600 z tej samej strony lokalnej instalacji. Błędy odczytu uszkodzonych danych pozostają widoczne. Ta poprawka obejmuje przypadek zgłoszony ze Steam. Wygląd na tamtej instalacji wymaga sprawdzenia.
- Launcher zapisuje tryb grafiki dla gry i edytora, zgłasza zbyt starą grę przy ręcznym wyborze Legacy i wykrywa zamknięcie procesu w ciągu 1,5 s od startu.

## Porównanie na Windows

[Przebieg testów i kod pomiaru](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48995963202)

Mediana pięciu prób w naprzemiennej kolejności. Siatka 512×512, sześć królestw, 300 obiektów, przesunięcia do 100 obiektów, 20 wywołań po 50 ms przy Turbo. Obydwa warianty wykonały 200 kroków. Porównanie starych i nowych funkcji w jednej kompilacji diagnostycznej. Test sprawdza symulację bez renderowania, z pustymi skryptami SI.

| Mgła | Odkrycie od startu | Pathfinding i szyki | Przed | Po |
|---|---|---|---:|---:|
| Wyłączona | Tak | Wyłączone | 187,4 ms | 56,7 ms |
| Wyłączona | Tak | Włączone | 181,6 ms | 56,9 ms |
| Wyłączona | Nie | Włączone | 187,8 ms | 146,5 ms |
| Włączona | Tak | Włączone | 179,9 ms | 137,9 ms |
| Włączona | Nie | Włączone | 187,4 ms | 144,8 ms |

Sprawdzono zgodność kroków, czasu w grze, generatora losowego, mgły, obrysów i siatki ruchu. Dodatkowe próby objęły zmianę sojuszy, wcześniejszy format widoczności oraz wszystkie cztery kombinacje ustawień mgły i eksploracji.

## Rozgrywka z SI na oryginalnych danych

[Program pomiarowy](https://github.com/sokkipl/OpenTzar-Slowianie/tree/122791873a28f8118510ab05fbb944e42c81526b/diagnostics/turbo) zbudowany dla Linuksa x64. Oryginalne archiwa WDT wczytano lokalnie. Mapa losowa 512×512, ziarno 42, jedno królestwo bez poleceń gracza i pięć sterowanych przez SI. Poziom normalny, Turbo, bez mgły, pełne odkrycie od początku, włączone ulepszone poruszanie i szyki. Silnik wywoływano co 100 ms czasu wejściowego. Pomiar obejmuje symulację i kontrole stanu co minutę, bez wczytywania mapy i rysowania klatek.

| Czas w grze | Liczba jednostek na końcu | Kroki | Przed | Po | Skrócenie czasu | Pary prób |
|---|---:|---:|---:|---:|---:|---:|
| 1 min | 35 | 1200 | 1,21 s | 0,71 s | 41,5% | 5 |
| 5 min | 98 | 6000 | 6,26 s | 4,06 s | 35,1% | 5 |
| 15 min | 337 | 18000 | 26,68 s | 20,15 s | 24,5% | 1 |
| 26 min | 836 | 31200 | 77,49 s | 64,64 s | 16,6% | 1 |

Najdłuższa rozgrywka miała limit 30 minut i zakończyła się w 26. minucie w obu wariantach. Końcowa suma BLAKE3 w obu próbach wyniosła `341349b4a9f7de9b07ac7c492a3d576cc093aa087c5db7a78fdd2fc7f88188d8`.

Każdy wiersz liczy czas od początku gry. Przy pięciu parach podano mediany, dłuższe próby są orientacyjne. Zgodność potwierdzono co minutę oraz przez porównanie pełnych sum BLAKE3 stanu końcowego. Różnica maleje wraz z rozwojem królestw. W późnej grze nadal rośnie koszt pozostałych obliczeń. Pomiar nie pozwala obiecać określonej liczby FPS.

## Kontrola panelu zgłoszonego przez testera

[Program kontrolny](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48996920497) wczytał lokalnie pełny zestaw elementów interfejsu w dwóch próbach. Pierwsza użyła rzeczywistych paneli 800×600 i 1024×768 z WDT. Druga zasymulowała w pamięci brak lewego panelu 1024 oraz zły wymiar prawego (800×600). Obie zakończyły się poprawnie. Pliki źródłowe pozostały niezmienione.

## Instalacja i powrót

1. W zakładce aktualizacji wybierz „Sprawdź launcher” i zainstaluj 0.19. Po ponownym otwarciu wybierz kanał PUBLICZNY i zaktualizuj grę do WMP-1.6.1. Nadal wymagana jest własna instalacja Tzara.
2. W Ustawieniach przycisk „Grafika” przełącza kolejno Auto, Vulkan i Legacy (starsze karty). Kliknij „Zapisz”. Auto szuka najpierw urządzenia Vulkan. Gdy karta ma problemy z Vulkanem, sprawdź ręcznie Legacy, które korzysta z ANGLE i Direct3D 11.
3. W razie problemu ustaw Auto i wybierz „Przywróć poprzednią wersję” w Ustawieniach, jeśli launcher ma kopię zapasową gry. Poprzedni [launcher 0.18](https://github.com/sokkipl/OpenTzar-Slowianie/releases/tag/launcher-v0.18) pozostaje dostępny.

## Weryfikacja wydania

- [Gra i kontrola zasobów](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48995328947). Baza WMP-1.6. Zmienia się OpenTzar.exe i dochodzą cztery pliki ANGLE wraz z licencją i opisem kompilacji.
- [Launcher 0.19](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48995272373). Zmienia się wyłącznie OpenTzarLauncher.exe. Testy ustawień i obszarów klikalnych przy dwóch wysokościach okna.
- [Próba ANGLE](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48996074749). Odczyt pikseli na Microsoft Basic Render Driver. Brak pomiaru na fizycznej karcie Intel HD 4400.
- [Procedura wydania i weryfikacji obu kanałów](../../.github/workflows/release-turbo.yml). Wymaga zgodności sum gry, launchera i aktualizacji różnicowej. Testuje instalację i powrót z zachowaniem pliku kontrolnego w katalogu zapisów.

Nie zmierzono FPS na mapie „O jeden most za blisko”. Do porównania na sprzęcie gracza potrzebny jest ten sam zapis, widok kamery, tryb grafiki, liczba królestw, ustawienia modów oraz prędkość. Należy porównać płynność i czas postępu gry, także w późnej fazie ze znaczną liczbą jednostek.

Testy kompilacji Windows objęły symulację, szyki, katalog edytora, zapis i odczyt WMP, zgodność obiektów, ptaki, polskie znaki oraz zasoby edytora. Jeden test utrzymania szyku po przesunięciu ścieżki został pominięty na Windows z powodu braku oryginalnej instalacji. Obie paczki przeszły skan Microsoft Defender.

| Plik | SHA-256 |
|---|---|
| OpenTzar_WMP_1_6_1_Windows_x64.zip | `50c6a59561bc6d394e3d3eb9b8923c5913b793e3a51d76684048645fda4bfc79` |
| OpenTzar_Launcher_0.19.zip | `3f1193da22503f60d02b665358fb7f8207244d0b217784eb6928fd25f1547ab9` |
| Aktualizacja różnicowa z WMP-1.6 | `1bcb72fd643497b2ea26e8dd098089814bbb927e73900a8c79683e204801bbe6` |

## Wynik publikacji

[Wszystkie trzy etapy wydania zakończyły się powodzeniem](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48997653922). Launchery 0.18 i 0.19 przeszły próbę aktualizacji różnicowej z WMP-1.6 i przywracania poprzedniej wersji. Plik kontrolny w katalogu zapisów przetrwał obie próby. Po zmianie kanałów komputer testowy Windows pobrał ponownie oba manifesty, pełną grę, aktualizację różnicową i launcher. Zweryfikował sumy, zainstalował publiczną grę przez launcher 0.18 i uruchomił kontrolę plików gry i autotest launchera 0.19.

- [Gra WMP-1.6.1](https://github.com/sokkipl/OpenTzar-Slowianie/releases/tag/wmp-public-1-6-1)
- [Launcher 0.19](https://github.com/sokkipl/OpenTzar-Slowianie/releases/tag/launcher-v0.19)

## Dodatkowa kontrola ruchu na lokalnych danych WDT

Porównano [WMP-1.6](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48997884518) z [WMP-1.6.1](https://github.com/sokkipl/OpenTzar-Slowianie/actions/runs/48997615080) na Linuksie x64, włącznie z próbą pominiętą na Windows. [Skrypt porównania](compare_movement.py) uruchamia te same zestawy testów dla obu wersji.

- Bez modów obie wersje zaliczyły 27/27 prób.
- Z modami obie zaliczyły 26/27. Test ruchu dziewięciu piechurów zakłada zachowanie indywidualnych miejsc według reguł podstawowej gry. Ulepszone poruszanie przydziela wolne miejsca wokół celu według odległości. W obu wersjach wszystkie dziewięć jednostek zajęło komplet pól kwadratu 3×3 wokół celu. Pozycja każdego piechura była identyczna między wersjami. Zmiana samego ustawienia szyków nie wpływała na wynik tej próby w WMP-1.6.1.
