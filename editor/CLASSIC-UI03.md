# Classic UI 03 – natywne okna dialogowe

Baza UI02: ef38301b2200cd5afa17fe8fbf9adabfa2882756. Izolowana paczka testowa, bez zmiany kanałów publicznych.

## Zmiany
- Natywne okno Nowa mapa, według wymiarów zasobu 222 (249×166 DLU), układ wyboru terenu/rozmiaru wzorowany na stronie 138, czcionka MS Sans Serif 8 pkt. Zatwierdzanie i anulowanie przez Windows. Obecny generator pustej mapy, brak obsługi losowej i importu obrazu. Nie kopiujemy zasobów ani kodu oryginalnego DLL do repozytorium.
- Mapa → Królestwa – surowce: tabela ośmiu graczy wzorowana na dialogach 234 i 231 (432×242 DLU), z kolejnością Pożywienie/Drewno/Złoto/Kamień. Pola numeryczne, zakres 0–1 000 000 000, całość zatwierdzana jako jedna operacja z cofnij/ponów. Pozostałe zakładki w tym dialogu są nieaktywne. Stare okno ogólnych ustawień królestw jest nadal dostępne.
- Zmiana surowców przechodzi przez istniejący mechanizm WMP i walidator silnika, bez modyfikacji pozostałych pól, obiektów ani źródłowej mapy. Zachowano ograniczenia edycji map ze skryptami. Na innych systemach istniejący interfejs zastępczy.

## Test ręczny na Windows
1. Ctrl+N, wybierz biom i rozmiar, anuluj (obecna mapa bez zmian). Powtórz, zatwierdź i sprawdź nową mapę; przy brudnej mapie potwierdź odrzucenie zmian.
2. Mapa → Królestwa – surowce. Ustaw różne liczby w kolumnach i wierszach. Anuluj, otwórz ponownie – żadna zmiana. Następnie OK; Ctrl+Z powinno cofnąć wszystkie pola, Ctrl+Y przywrócić. Nieprawidłowa wartość ma pozostać w oknie z komunikatem.
3. Zapisz kopię, wczytaj ją ponownie i sprawdź zasoby w grze oraz edytorze. Zweryfikuj, że oryginalny plik nie został zmieniony.

Ograniczenia: szablony zostały odtworzone z pomiarów, nie są pełnymi kopiami oryginału. Brak jeszcze natywnego okna ogólnego, edytowalnych właściwości obiektów, scenariuszy, grupowego zaznaczania, losowych map i pełnej obsługi przedmiotów. Testy automatyczne nie zastępują ręcznego sprawdzenia GUI.
