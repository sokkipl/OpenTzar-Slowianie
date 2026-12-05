# Classic UI 08 – walidacja komunikatów wyzwalaczy

Baza: UI07 261cf8db6cbfaab0b661d1cfc2710a88219bc259. Oddzielny kandydat, bez publikacji.
- Walidacja komunikatu w oknie wyzwalacza przed jego zamknięciem: 1–500 znaków po usunięciu skrajnych spacji, poprawny UTF-16 oraz kodowanie silnika Tzara.
- Niepoprawny komunikat pokazuje błąd i pozostawia otwarte okno z fokusem na polu tekstowym. Nie zmienia mapy, nie traci wpisanego tekstu.
- Zwycięstwo i porażka nie wymagają treści komunikatu.
- Walidacja jest współdzielona z zapisem WMP; dodatkowe testy regresji dla pustej treści, niepoprawnego kodowania i limitu.
- Bez zmian interpretera, formatu map, identyfikatorów klas, launchera i mechaniki gry.

Test ręczny: utwórz wyzwalacz z pustą treścią, popraw tekst bez ponownego otwierania okna, zapisz i odczytaj kopię WMP. Sprawdź akcję zwycięstwa z pustym polem. Ograniczenia UI07 pozostają aktualne (editor/CLASSIC-UI07.md).
