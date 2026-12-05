# Classic UI 05 – zaznaczanie grupowe

Baza UI04: 5548efbcc0359c5f758aed8e3574cc1747ea7ead. Osobny kandydat, nie zmienia publicznego wydania.

## Obsługa
- Narzędzie zaznaczania: przeciągnij LPM prostokąt wokół obiektów. Pojedynczy klik nadal wybiera jeden obiekt. Zielone obrysy pokazują grupę, biała ramka – zaznaczany obszar. Do grupy trafiają obiekty o jednoznacznym ID, których punkt zakotwiczenia mieści się w prostokącie (limit 512).
- PPM przenosi grupę o wspólne przesunięcie, zachowując wzajemne pozycje; pierwszy obiekt w kolejności WMP stanowi kotwicę. Del usuwa grupę. Ctrl+Z/Ctrl+Y cofa/ponawia jedną operację grupową. Esc kończy zaznaczenie. Istniejące Alt/Ctrl+przeciągnięcie dla pojedynczych obiektów bez zmian.
- Przesunięcie sprawdzane jest względem końcowego układu całej grupy, przez istniejący walidator terenu/kolizji silnika. Jeśli dowolny obiekt nie może stanąć na danym polu, całość zostaje odrzucona. Zmiana trafia do historii dopiero po odczycie WMP i przygotowaniu sceny. Zapis nadal do nowego pliku.

## Test ręczny
1. Wstaw trzy jednostki w sąsiednich polach, zaznacz przeciągając LPM w obu kierunkach. PPM przesuń o jedno pole, sprawdź zachowanie wzajemnych pozycji. Ctrl+Z/Ctrl+Y.
2. Powtórz przy przeszkodzie lub granicy mapy: nie wolno przesunąć części grupy. Del usuń, Ctrl+Z przywróć. Otwórz inną mapę, sprawdź wyczyszczenie zaznaczenia.
3. Powtórz z katalogiem po obu stronach, przy różnych skalach i z minimapą. Zapisz kopię, wczytaj ponownie. Zweryfikuj źródłowy WMP.

Ograniczenia: operacje grupowe dotyczą tylko prostych, bezpiecznych 56-bajtowych rekordów jednostek i budynków. Obiekty rozszerzone (np. mury), mapy ze skryptami i niejednoznaczne ID nie są modyfikowane. Kopiowanie i edycja parametrów całej grupy nie są jeszcze wdrożone. Testy transakcji wykorzystują deterministyczny walidator testowy; rzeczywiste kolizje silnika oraz GUI wymagają testu na Windows. Nie zmieniono mechaniki gry, formatu WMP ani rejestru klas.
