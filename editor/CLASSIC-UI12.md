# Classic UI 12 – edycja czasu wyzwalaczy

Baza UI11: 36ec0a2a90c7fc86fe40a823b5870644d150f227. Kandydat izolowany, bez publikacji.
- Mapa → Edytuj czas wyzwalacza: wybór istniejącej reguły i zmiana 1–86400 sekund.
- Edycja wyłącznie kanonicznych skryptów bez obcych zależności. Zmieniany jest tylko natywny rekord Delay oraz maksymalna długość rekordu w nagłówku, jeśli potrzebna. Parser gry potwierdza pełną zgodność pozostałych reguł. Zachowana transakcja, cofanie i ponawianie.
- Testy: granice, nieznane reguły, obce rekordy, niezmienione pozostałe bajty, zapis/odczyt/undo/redo.
- Test ręczny: utwórz timer 30 s, zmień na 5 s, zapisz, otwórz ponownie, sprawdź czas w grze oraz Ctrl+Z/Ctrl+Y. Sprawdź odrzucenie 0 s i 86401 s.
- Następne zadanie: tworzenie jednostek. CI pokazuje fragmenty faktycznie złożonego parsera i interpretera związane z tworzeniem obiektów; bez zgadywania kodów WMP. Nie dodano jeszcze akcji tworzenia jednostek.
