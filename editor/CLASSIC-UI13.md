# Classic UI 13 — etap 1, nacje w natywnych akcjach Spawn

Baza UI12: df251a36efabec889614dfd5839d227bc0aef5db (CI success).
Izolowany kandydat. Nie publikować na kanale launchera.

- Natywna akcja WMP 16 (Spawn) wcześniej mapowała każdą nację poza 1–3 na Europę. W złożonym silniku używa teraz wspólnego rejestru: 0 zachowuje znaczenie europejskiego bloku, 1–3 pozostają bez zmian, Słowianie zachowują własne ID, zarejestrowane dodatkowe nacje muszą obsługiwać wskazaną klasę. Nieznane ID lub niedozwolona klasa moda nie tworzą zastępczej jednostki.
- Test jednostkowy sprawdza klasy i ID 0, 1–3, Słowian oraz fikstury Survey i brakującego moda. Nie jest to jeszcze test rozgrywki.
- Przed udostępnieniem formularza Spawn należy potwierdzić format Area, dodać zapis akcji, walidację zależności mapy od modów używanych wyłącznie w skryptach, test WMP roundtrip i próbę wykonania w grze (w tym brak moda).
- CI wypisuje kontrakt Area i interpretera. Formularz tworzenia jednostek oraz posiłki nie zostały jeszcze dodane.
