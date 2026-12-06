# Script Pack 01

Baza AI01 po poprawce kompilacji: 4c140045863ebedcf9716648cf371978bd93f23d. Pakiet trzech funkcji, osobna gałąź.

1. Mapa → Kolejność / usuń akcję: wybór reguły wieloakcyjnej, kroku i przesunięcia w górę lub w dół. Zmienia się wyłącznie kolejność odniesień w regule; nazwy rekordów akcji (w tym ID celów misji) pozostają identyczne.
2. W tym samym oknie można usunąć pojedynczy krok. Nie usuwamy jedynej akcji reguły tym poleceniem; dostępne pozostaje usuwanie całej reguły. Nie usuwamy celu z odwołaniem z innej akcji. Akcja kończąca musi pozostać ostatnia; opóźnienie pozostaje na początku. Reguły cykliczne nie podlegają edycji kroków.
3. Po zaznaczeniu grupy jednostek lub budynków (2–512) nowe warunki: zniszczenie dowolnego albo wszystkich zaznaczonych obiektów. Natywne zdarzenie Destroyed z listą ID i flagą all, zachowanie zgodne z selektorem silnika. To pierwszy zestaw warunków złożonych, nie pełny edytor wyrażeń logicznych.

Wszystkie operacje w jednej transakcji Workspace, parser oraz kanoniczna kontrola całego skryptu, Ctrl+Z/Ctrl+Y. Kopiowanie rezerwuje ID grupy. Testy: zmiana kolejności bez modyfikacji danych akcji, odrzucenie przeniesienia zakończenia przed inne akcje, usunięcie pierwszej i ostatniej, dodanie kolejnej, ochrona celu, oba selektory grupy i zachowanie ID. Test praktyczny wymagany w uruchomionej grze: zniszczenie pierwszego i ostatniego obiektu, sekwencja akcji po czasie, zapis/odczyt WMP. Nie zmieniano main, launchera ani aktualizacji publicznych. Nie publikować przed zaliczeniem CI i testem praktycznym.

Następny pakiet: właściwości bohaterów, ekwipunek, nazwy i portrety (nazwy/portrety jako jedna funkcja).
