# Classic UI 01 – test edytora

Baza silnika: 97487bae1ca9a88141dc3055e57f99ae0317a231 (silnik publicznego WMP-1.1). Testowy launcher pracuje wyłącznie w katalogu Test. Nie aktualizuj instalacji publicznej z tej paczki. Rozpakuj ZIP do nowego folderu, wskaż oryginalnego Tzara i wybierz Edytor map.

## Kryteria akceptacji
- Edytor startuje w zmaksymalizowanym oknie, niezależnie od ustawienia pełnego ekranu gry.
- Menu Plik/Edycja/Widok/Mapa/Pomoc otwiera natywne menu Windows; anulowanie nie zmienia mapy.
- Widok: chowanie każdego paska i katalogu działa, a kamera nie przeskakuje względem środka widocznej mapy.
- Przeciąganie prawej krawędzi katalogu zmienia szerokość bez wstawiania obiektów; zakładki mieszczą się.
- Pasek graczy jest widoczny dla obiektów, pędzle dla terenu.
- Minimapę można przeciągać; biały prostokąt odpowiada widocznemu fragmentowi mapy, również po zmianie zoomu.
- Lokalizator wybiera i centruje istniejący obiekt; nie zmienia danych mapy. Niejednoznaczne ID nie są edytowane.
- Wczytaj Survey.wmp, zmień teren i wstaw obiekt Słowian, zapisz kopię i otwórz ponownie. Zweryfikuj brak zmian w pliku źródłowym.

## Zakres
Pierwszy etap odtworzenia TzarEdita na podstawie instrukcji z 1999 r., rozdz. 1. Natywne są menu rozwijane i istniejące dialogi plików. Pozostałe kontrolki nadal korzystają z renderera edytora; nie jest to pełna kopia interfejsu. Brakuje dokowania po prawej, odczytu oryginalnych ikon z instalacji, edytowalnych właściwości, wyboru grupowego, pełnych katalogów i edycji reguł/wyzwalaczy. Nie zmieniano formatu WMP, klas ani mechaniki gry.
