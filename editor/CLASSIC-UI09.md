# Classic UI 09 – edycja komunikatów wyzwalaczy

Baza UI08 5992517c3134c56178b8c22b5ee7c24e5ab4288b. Oddzielny kandydat, bez publikacji.
- Mapa → Edytuj komunikat wyzwalacza: wybór akcji, edycja istniejącej treści, walidacja przed zamknięciem okna.
- Obsługiwane wyłącznie jednoznaczne, kanoniczne komunikaty OpenTzara z pojedynczym odwołaniem z odpowiadającej reguły. Pozostałe skrypty są tylko do odczytu.
- Zmiana zachowuje identyfikator akcji, kolejność i bajty pozostałych rekordów, zdarzenia i reguły; zwiększa rozmiar maksymalnego rekordu tylko w razie potrzeby. Parser silnika musi potwierdzić dokładnie oczekiwany wynik.
- Zapis transakcyjny, Ctrl+Z/Ctrl+Y, test ponownego otwarcia. Brak zmian interpretera i mechaniki gry.

Test ręczny: utwórz dwa wyzwalacze, zapisz kopię mapy, otwórz ponownie. Zmień komunikat, anuluj osobną edycję, cofnij i ponów. Sprawdź podgląd i wykonanie scenariusza w grze. Nadal brak pełnej edycji/usuwania reguł i timerów.
