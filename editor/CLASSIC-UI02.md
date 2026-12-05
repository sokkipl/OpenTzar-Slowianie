# Classic UI 02 – oryginalne zasoby i katalog

Baza: UI01 (7af14431ced5f1d1aa8c536b2516cb3207bf29ef), silnik WMP-1.1. Oddzielny kandydat; nie łączyć z publicznym kanałem przed sprawdzeniem UI01 i UI02.

## Zmiany
- Oryginalny TzarEdit.exe z legalnej instalacji otwierany wyłącznie jako zasób danych (LoadLibraryExW, AS_DATAFILE | AS_IMAGE_RESOURCE). Nie uruchamiamy jego kodu. Dopasowanie ikon do istniejących działań OpenTzara po jednoznacznych identyfikatorach poleceń menu i zasobów RT_TOOLBAR/RT_BITMAP. Nieobsługiwane zasoby lub nieznane polecenia zachowują ikony zastępcze. Żadna oryginalna grafika ani EXE nie wchodzi do ZIP-a. Raport tekstowy: Test/UserData/editor-original-art.log.
- Pierwsze dziewięć przycisków w układzie instrukcji oryginału: nowa, otwórz, zapisz, zaznacz, usuń, właściwości, katalog, minimapa, lokalizator. Dalej pomoc i dodatkowe narzędzia OpenTzara.
- Katalog można dokować po lewej lub prawej z menu Widok, zmieniać szerokość i chować. Kamera, obszar kliknięcia i minimapa uwzględniają dokowanie.
- Wszystkie indeksy dostępne wcześniej przez przewijanie wariantów drzew/klifów są teraz wybieralne bezpośrednio. Poprawność na konkretnym terenie ocenia istniejący silnik. Nie wprowadzamy zastępczych rekordów przedmiotów.

## Testy
1. Rozpakować osobno, uruchomić testowy launcher, wskazać instalację GOG, kliknąć Edytor map.
2. Sprawdzić raport ikon i porównać dopasowane ikony z TzarEditem. Jeżeli raport ma zero ikon, potrzebna jest analiza formatu zasobów konkretnego wydania gry; nie oznacza to błędu WMP.
3. Przełączać stronę katalogu i szerokość, sprawdzić, czy środek mapy i ramka minimapy nie zmieniają położenia. Kliknąć skrajne pola mapy, sprawdzić przewijanie i pędzle.
4. Wstawić drzewo/klif na zgodnym terenie, cofnąć i ponowić. Otworzyć Survey.wmp, zapisać kopię, wczytać ponownie.
5. Wstawić jednostki/budynki czterech nacji z istniejącego wspólnego rejestru.

Ograniczenia: rzeczywisty TzarEdit.exe nie jest dostępny na CI; testowany jest syntetyczny PE z menu, bitmapą i zasobem paska. Brak gwarancji zgodności formatu wszystkich wydań Tzara. Nie ma jeszcze pływającego katalogu, pełnych natywnych kontrolek drzewa, dwóch neutralnych kolorów graczy (Rescue/Nature), oryginalnych przedmiotów, edytowalnych właściwości, zaznaczania grupowego ani edycji reguł i wyzwalaczy. Format WMP i mechanika gry bez zmian.

Wzorzec układu: Tzar Editor Manual, strony 1–3, rozdział 1. Specyfikacja zasobów: Microsoft TN024 (RT_TOOLBAR), dokumentacja LoadLibraryExW i Win32 resource APIs.
