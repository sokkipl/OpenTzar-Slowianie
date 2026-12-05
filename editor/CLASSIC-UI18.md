# Classic UI 18 – rozkazy ruchu

Baza UI17: 010e89e65f393e66260bbb37819253e5c049b58d (CI w toku przy rozpoczęciu). Nie publikować.

Zaznacz pojedynczą jednostkę lub grupę, opcjonalnie Mapa → Zaznacz obszar wyzwalacza, następnie Nowy wyzwalacz → Przesuń zaznaczone jednostki. Ustaw warunek i prostokąt celu. Przy warunku obszarowym cel ruchu jest osobny. Akcja natywna WMP 18 Order, MOVE=1, lista istniejących ID, prostokąt. Nie zmieniamy interpretera, pathfindingu ani AI. Walidacja ID, granic, duplikatów, zapis i odczyt przez parser; usuwanie, zmiana czasu i undo/redo przez dotychczasowe mechanizmy.

Testy automatyczne: natywny rekord, odrzucanie niepoprawnych danych, formularz, usuwanie i timer. Test ręczny: pojedyncza jednostka oraz oddział, rozkaz po 5 s i po zdarzeniu, cel na wolnym terenie, zachowanie po śmierci części grupy, zapis/odczyt, cofanie. Nie potwierdzono jeszcze ruchu w rozgrywce. Nie dodano rozkazów ataku ani patrolu. Kolejny etap: zmiana właściciela.
