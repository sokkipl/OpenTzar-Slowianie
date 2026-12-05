# Classic UI 21 – cykliczne posiłki

Baza UI20: dd80b840d5b6e89f0c8b9c6c9c35930e30d9e87e (CI w toku przy rozpoczęciu). Nie publikować.

Mapa → Nowy wyzwalacz → Cyklicznie (tylko posiłki) → Utwórz jednostki / posiłki. Odstęp 10–86400 sekund, pierwsza fala po upływie ustawionego czasu, kolejne po tym samym czasie plus cykl sprawdzania reguły. Natywne akcje Delay (27), Spawn (16), KeepRule (10), potwierdzone w diagnostyce 47579112930. Nacja, królestwo, jednostka, liczebność i obszar jak w dotychczasowym formularzu. Fale powtarzają się bez limitu liczby fal; nie dodano automatycznego rozkazu ataku ani warunku zakończenia. Rozsądnie dobrać liczebność, aby nie przeciążyć mapy. Edycja posiłków, czasu (z walidacją minimum) i usuwanie pozostają dostępne. Nie zmieniano silnika, AI, pathfindingu ani launchera.

Testy parsera: kolejność trzech akcji, roundtrip, minimalny odstęp, blokada innych akcji cyklicznych, edycja i usuwanie. Test ręczny: 3 jednostki co 10 s; obserwować pierwsze trzy fale, interwał, zapis/odczyt WMP, zachowanie po pokonaniu właściciela, cofanie, brak moda. Sprawdzić wydajność i warunki zakończenia misji. Następne: cele i zadania misji.
