# Classic UI 22 – cele misji

Baza UI21: 5bbad2b7310e5e563fb31b062495ee7f50264fca (walidacja w toku). Nie publikować.

Mapa → Nowy wyzwalacz → Dodaj cel misji. Wpisz treść 1–500 znaków i wybierz warunek. Następnie utwórz wyzwalacz Zakończ cel misji i wskaż wcześniej dodany cel. Natywne akcje WMP 0 AddQuest (bez portretu) i 1 RemoveQuest. Zakończenie usuwa cel z listy zadań, samo nie przyznaje zwycięstwa. Nie usuwać reguły dodającej cel, jeśli odwołuje się do niej reguła kończąca; najpierw usuń tę drugą. Wybór zakończenia dostępny tylko dla rozpoznanych skryptów OpenTzara; nie zgadujemy referencji w obcych skryptach. Brak cyklicznego dodawania celów. Nie zmieniano runtime.

Testy: parser, polskie znaki, rozpoznanie celu, referencje, ochrona usunięcia, formularz, odrzucanie niepoprawnego tekstu. Test ręczny: cel na starcie, usunięcie po 30 sekundach lub po zdarzeniu, lista celów w grze, zapis/odczyt WMP, undo/redo. Sprawdzić kolejność warunków: zakończenie przed dodaniem celu nie gwarantuje późniejszego usunięcia. Następne: dyplomacja, integracja i edytor kampanii.
