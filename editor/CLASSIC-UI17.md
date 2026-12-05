# Classic UI 17 – grupa w obszarze

Baza UI16: 8da5a45bc3a6cd6f8216785c4061a98d8e329db7, CI w toku w chwili implementacji. Nie publikować.

Zaznacz grupę 2–512 żywych jednostek, Mapa → Zaznacz obszar wyzwalacza, następnie Nowy wyzwalacz. Dostępne warunki: dowolna z zaznaczonych jednostek lub wszystkie zaznaczone jednostki w obszarze. Natywne WMP InArea (1004), jawna lista ID i flaga all. Nie obejmuje jednostek utworzonych później; warunek obecności, nie wykrywanie przekroczenia granicy. Jednorazowe akcje jak w UI16. Nie mieszamy budynków z jednostkami i nie zastępujemy brakujących ID.

Testy parsera: oba warianty, usuwanie jednej reguły bez naruszenia drugiej, odrzucanie pustej listy, duplikatów, ID 0 i nadmiernej liczby jednostek. Test ręczny: trzy jednostki poza obszarem, wprowadzać kolejno, porównać aktywację dowolnej i wszystkich, sprawdzić śmierć jednostki, ponowne wejście, zapis/odczyt i cofanie. Następne: rozkazy skryptowe, zmiana właściciela, cykliczne fale.
