# Classic UI 16 – jednostka w obszarze

Baza: 021606625739189e5aaa5d496d7278f38187a27e (UI15 + poprawki, walidacja w toku). Nie publikować.

Zaznacz pojedynczą istniejącą jednostkę, Mapa → Zaznacz obszar wyzwalacza, przeciągnij LPM, Mapa → Nowy wyzwalacz. Warunek „Jednostka #ID w obszarze” używa natywnego zdarzenia WMP 1004 (InArea), jawnego ID jednostki i prostokąta. Zdarzenie jest warunkiem obecności, nie wykrywa przejścia przez krawędź; jeśli jednostka stoi tam na starcie, warunek może być spełniony od razu. Akcja: komunikat, zwycięstwo/porażka lub posiłki (osobny prostokąt). Nie zmieniać oryginalnego interpretera. Ochrona granic mapy, ID, surowych rekordów i obcych reguł; usuwanie i undo/redo.

Test ręczny: jednostka poza obszarem, wejście do obszaru, wykonanie akcji jeden raz, wyjście i ponowne wejście, zapis/odczyt WMP, usunięcie wyzwalacza, cofnięcie. Osobno sprawdzić jednostkę już wewnątrz na starcie. Na razie pojedyncza jednostka, bez selektorów grup i cyklicznych fal.
