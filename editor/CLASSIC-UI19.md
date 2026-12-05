# Classic UI 19 – zmiana właściciela

Baza UI18: 99ccfe024e3ffc170d33881619f7c337d9563345 (CI w toku przy rozpoczęciu). Nie publikować.

Zaznacz jednostkę, budynek lub grupę do 512 obiektów. Mapa → Nowy wyzwalacz → Przekaż zaznaczone obiekty – G[n]. Wybierz aktywne królestwo i warunek zdarzenia. Format potwierdzony w przebiegu diagnostycznym 47577496331: akcja WMP 3 Owner(Selector,u8), wykonywana przez transfer_owner. Selektor jawnych ID z all=false przekazuje istniejące obiekty nawet jeśli część grupy zginęła. Bez zmiany klasy/nacji w rekordzie akcji. Nie zmieniano silnika ani AI.

Testy: parser, usuwanie i zmiana czasu, niepoprawne ID, duplikaty, docelowe królestwo, formularz. Test ręczny: przejęcie jednostki, budynku i grupy mieszanej, obiekty różnych nacji, śmierć części grupy, kolory/sterowanie i zachowanie atrybutów po transferze, zapis/odczyt WMP oraz undo/redo. Działanie runtime wymaga potwierdzenia. Następne: rozkazy ataku i patrolowania.
