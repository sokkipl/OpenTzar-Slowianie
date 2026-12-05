# Classic UI 14 – edycja posiłków

Baza UI13: 7d9fdeebf53b8fb618fee8ea7da07e5b9eee30fc; CI bazy jeszcze niepotwierdzone w chwili rozpoczęcia. Nie publikować.

Mapa → Edytuj posiłki: wybór istniejącego kanonicznego wyzwalacza, aktualne wartości jednostki, nacji, królestwa, liczebności i prostokąta. Zmienia się tylko rekord akcji Spawn; warunek, timer i inne rekordy pozostają bez zmian. Nieznane lub niedostępne klasy nie są zastępowane. Obce skrypty są chronione przed niepewną edycją. Anulowanie nie zmienia mapy.

Testy: edycja natywnego rekordu, zachowanie innych akcji i czasu, odrzucanie obcego skryptu, zapis/odczyt stanu, undo/redo i wstępnie wypełniony formularz. Test ręczny: utwórz 5 posiłków po 10 s, zmień na 15 innej nacji i przesunięty obszar; sprawdź zapis, ponowne otwarcie, cofnięcie, ponowienie i wykonanie w grze. Następne: wybór obszaru myszą, kolejne typy zdarzeń i akcji. Brak cyklicznych fal.
