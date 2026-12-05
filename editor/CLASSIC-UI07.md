# Classic UI 07 – pierwsze natywne wyzwalacze WMP

Baza UI06: bdeb8e1d8d6aa5bc11212e3038efda286d8de5c6. UI01–06 przeszły kompilację i testy automatyczne. Oddzielny kandydat, bez publikacji.

## Zmiany
- Mapa → Nowy wyzwalacz: warunek rozpoczęcia mapy albo zniszczenia zaznaczonego, jednoznacznego obiektu. Akcja: komunikat z własnym tekstem, zwycięstwo lub porażka wskazanego aktywnego królestwa. Reguła jednorazowa, własne identyfikatory `ot_event_N`, `ot_action_N`, `ot_rule_N`.
- Rzeczywiste rekordy WMP: 32-bajtowa nazwa, kind u16, długość u16, ładunek. Zdarzenie 1001, akcje 8/9/15, reguła z warunkiem i nazwą akcji. Źródło: dokładny parser `src/src/script.rs`, `script/expr.rs` i wykonanie `gameplay/scripting.rs` z bazowego archiwum TEST19, bez modyfikacji interpretera. Liczniki nagłówka w kolejności reguły/akcje/zdarzenia/maksymalna długość. Nowe nazwy nie kolidują z istniejącymi nazwami (bez względu na wielkość liter). Tekst sprawdzany przez kodowanie silnika.
- Brakujące człony `.events`, `.actions`, `.rules` dodajemy do istniejącego katalogu misji; nie rekonstruujemy pozostałych członów. Stare rekordy pozostają bajtowo niezmienione. Nieobsługiwane lub niejednoznaczne rekordy blokują dopisywanie. Nowy skrypt przechodzi porównanie wyniku parsera z oczekiwanym skryptem oraz ponowny odczyt całej mapy.
- Cofanie i ponawianie obejmuje także pierwsze dodanie brakujących członów. Podgląd skryptów pokazuje poprawną kolejność liczników nagłówka.

## Test ręczny
1. Utwórz pustą mapę, rozmieść graczy i jednostki, dodaj komunikat na rozpoczęcie. Sprawdź podgląd, Ctrl+Z (brak reguły), Ctrl+Y, zapisz kopię i otwórz. W grze sprawdź komunikat na starcie.
2. W świeżej kopii mapy zaznacz jednostkę lub budynek, dodaj warunek zniszczenia i komunikat. Zniszcz wskazany obiekt w grze, sprawdź jednorazowe wystąpienie akcji. Oddzielnie przetestuj zwycięstwo i porażkę wskazanego królestwa.
3. Dodaj kolejne reguły, zmień mgłę w ustawieniach scenariusza, sprawdź zachowanie istniejących rekordów po zapisie i odczycie. Przetestuj mapę z wcześniejszym skryptem; odmowa na nieobsługiwanym rekordzie nie może zmieniać mapy.

Ograniczenia: trzy typy akcji i dwa warunki; nie ma jeszcze graficznej edycji/usuwania poszczególnych istniejących reguł, dowolnych wyrażeń, timerów, tworzenia jednostek i pełnej obsługi kampanii. Istniejąca blokada edycji obiektów/terenu na mapach ze skryptami pozostaje aktywna (najpierw rozmieść obiekty, potem dodaj wyzwalacze). Testy automatyczne sprawdzają format i odczyt, nie rzeczywiste zachowanie GUI i wykonanie scenariusza w grze. Produkcja, launcher publiczny i mechanika gry bez zmian.
