# Classic UI 13 — natywne tworzenie jednostek i posiłków

Baza UI12: df251a36efabec889614dfd5839d227bc0aef5db (CI success).
Izolowany kandydat. Nie publikować na kanale launchera.

- Mapa → Nowy wyzwalacz → Utwórz jednostki / posiłki. Warunki: start, czas od startu, zniszczenie zaznaczonego obiektu. Drugi dialog wybiera jednostkę i nację z aktualnego katalogu edytora, aktywne królestwo, 1–1000 jednostek i prostokąt pól.
- Natywna akcja WMP 16 (Spawn): jawna klasa, liczba, właściciel, prostokąt i nacja; zapis sprawdzany przez parser. Zachowane operacje usuwania, edycji czasu i undo/redo.
- Silnik zachowuje 0 jako historyczną Europę, 1–3 bez zmian, Słowian pod ich ID i zarejestrowane nacje obsługujące klasę. Brakująca nacja nie jest zastępowana Europą. Zależności modów w skryptach trafiają do manifestu WMP.
- Testy automatyczne obejmują parser, workspace, formularz, rozpoznawanie nacji, granice mapy, brak moda i cofanie. Wynik wymaga CI; nie potwierdzono jeszcze faktycznej rozgrywki.
- Test ręczny: na świeżej mapie wybierz wolny prostokąt; dodaj 5 europejskich i 5 słowiańskich jednostek po 5 s; zapisz i otwórz WMP ponownie; uruchom w grze, sprawdź właściciela, nację, czas i położenie. Powtórz z modową nacją Survey; brak moda po zapisie ma dać komunikat zamiast zastępowania jednostek. Sprawdź cofanie, ponawianie, zmianę czasu, usuwanie i anulowanie drugiego dialogu.
- Ograniczenia: współrzędne wpisywane liczbowo, nie przez zaznaczenie obszaru myszą. Silnik losuje pola; zajęte pola mogą zmniejszyć liczbę utworzonych jednostek. Brak cyklicznych fal, edycji parametrów istniejącego Spawn i pełnego edytora kampanii.
