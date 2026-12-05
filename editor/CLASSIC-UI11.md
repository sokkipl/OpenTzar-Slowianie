# Classic UI 11 – wyzwalacze czasowe

Baza UI10 4ba8ccdd7dcf88b7eb3ca885c1f79859acd46e2b. Izolowany kandydat, bez publikacji.
- Mapa → Nowy wyzwalacz → Po upływie czasu od startu: 1–86400 sekund; komunikat, zwycięstwo lub porażka.
- Natywna akcja WMP 27 (Delay) z tekstem liczby milisekund, następnie dotychczasowa akcja w jednej jednorazowej regule. Źródło: przypięty TEST19, src/src/script.rs (174–175, 412), src/src/gameplay/scripting.rs (419–462, 962–971). Nie zmieniamy interpretera, kolejki gry ani zegara.
- Edycja komunikatu i usuwanie całej reguły wraz z opóźnieniem; ochrony skryptów UI10 zachowane. Test parsera, limitu, archiwum WMP, ponownego odczytu i cofania.
- Test ręczny: komunikat po 5 s i 30 s, zwycięstwo po 60 s w osobnej mapie, pauza, ponowny zapis, edycja i usunięcie. Czas symulacji, nie zegar ścienny. Nie ma jeszcze powtarzanych timerów ani dowolnych wyrażeń czasowych.
