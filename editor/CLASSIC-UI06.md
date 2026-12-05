# Classic UI 06 – ustawienia scenariusza i podgląd wyzwalaczy

Baza UI05: 5d7d3f5225eda3d5025ed30f3737e525747464a4. Oddzielny kandydat testowy; nie zmienia produkcji.

## Zmiany
- Mapa → Ustawienia scenariusza: natywne okno edycji mgły wojny, odkrycia mapy oraz limitu populacji. Wykorzystuje istniejące pola WMP (0x4e, 0x4f, 0x128), zweryfikowane z `GameRules::from_header`. Niezmienione pola zachowują nawet nietypową reprezentację starszych map. Jedna operacja z cofnij/ponów.
- Mapa → Zdarzenia, akcje i reguły – podgląd: liczby z nagłówka, rozmiary członów i wynik tego samego parsera skryptów co gra. Lista odczytanych rekordów, przewijany tekst z limitem 24 kB. Błąd parsera wyświetla komunikat, nie zastępuje skryptu pustym.
- Bezpieczna zmiana wyłącznie powyższych pól nagłówka również dla scenariuszy ze skryptami; wszystkie pozostałe człony archiwum muszą być bajtowo identyczne po ponownym odczycie. Test referencyjnej mapy zawierającej 1 zdarzenie, 1 akcję, 1 regułę, obiekt i nieznany człon. Test undo/redo i niekanonicznych flag.

## Test ręczny
1. Otwórz zwykły WMP i scenariusz ze skryptem. Zobacz podgląd wyzwalaczy. Anuluj ustawienia – mapa bez zmian.
2. Zmień mgłę, odkrycie i populację, zatwierdź. Sprawdź Ctrl+Z/Ctrl+Y. Zapisz kopię, wczytaj ją ponownie, porównaj podgląd skryptów oraz zachowanie w grze.
3. W kampanii silnik może nadpisywać niektóre parametry nagłówka zgodnie z jej regułami; edytor nie zmienia tej mechaniki.

Ograniczenia: to pierwszy etap edycji scenariuszy, nie pełny edytor wyzwalaczy. Nie można jeszcze tworzyć, usuwać ani modyfikować zdarzeń, akcji i reguł; ich rekordy zachowujemy bez zmian. Nie dodano edycji kampanii ani nie zmieniono ograniczeń innych operacji na mapach ze skryptami. Podgląd wykorzystuje reprezentację diagnostyczną parsera, a nie odtworzony wizualnie panel oryginału. Windows GUI wymaga testów ręcznych.
