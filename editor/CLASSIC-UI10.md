# Classic UI 10 – usuwanie wyzwalaczy

Baza UI09 7432538b786b7e316aa35b7c284a228d74fcae04; izolowany kandydat, bez publikacji.
- Mapa → Usuń wyzwalacz: lista reguł i potwierdzenie w natywnym oknie. Usuwa regułę, jej akcję oraz własne zdarzenie, jeśli istnieje.
- Wyłącznie mapy z kompletem kanonicznych prostych rekordów OpenTzara. Obce, osierocone, niejednoznaczne lub niestandardowe skrypty blokują operację; pozostają nienaruszone.
- Zachowanie nazw, kolejności i bajtów pozostałych rekordów, aktualizacja liczników i ponowny odczyt silnika. Nowy wyzwalacz może wykorzystać zwolnioną nazwę skryptu; ID klas i obiektów bez zmian.
- Cofanie i ponawianie, test ponownego otwarcia. Po usunięciu ostatniego skryptu zwykła edycja mapy jest możliwa, o ile nie ma innych blokad bezpieczeństwa.
- Test ręczny: dodaj 2 reguły, usuń jedną, zapisz i otwórz kopię, sprawdź pozostały komunikat w grze, cofnij i ponów usunięcie. Na mapie z obcymi skryptami sprawdź odmowę bez modyfikacji danych.
- Brak timerów, pełnej edycji dowolnych skryptów i kampanii. Publiczny launcher, format WMP i mechanika bez zmian.
