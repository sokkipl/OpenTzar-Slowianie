# Classic UI 04 – właściwości obiektów

Baza: UI03, 87bdfc045f12c020c06b8a39ec29c95968ffa0f9. Osobna paczka testowa, bez aktualizacji produkcji.

## Zmiany
- Natywne okno właściwości: HP, maks. HP, atak, obrona, widzenie, mana i maks. mana. Styl klasycznego dialogu, nie kopia 1:1 szablonu oryginału.
- 0 oznacza dziedziczenie wartości klasy dla pól 16-bitowych; widzenie 255 oznacza balans, 0 oznacza 5. Niezmienione pola zachowują oryginalną wartość i flagę. Mana: przy zmianie obie wartości jawne albo obie dziedziczone. Wartości jawne nie mogą przekroczyć jawnego maksimum.
- Jedna transakcja WMP, z cofnij/ponów. Ponowny odczyt przez silnik i kontrola innych rekordów. Zapis wyłącznie do nowej mapy, jak dotąd.
- Edycja tylko zweryfikowanych podstawowych 56-bajtowych rekordów jednostek i budynków, bez nieznanych flag, nazw, skryptów i niejednoznacznych identyfikatorów. Rozszerzone rekordy, w tym mury, nadal tylko do odczytu. Nazwa, właściciel i dodatkowe pola bohatera nie są jeszcze edytowalne. Nie zmieniano klas, nacji, formatu map ani balansu gry.

## Test ręczny
1. Wstaw jednostkę i zwykły budynek każdej z czterech nacji. Otwórz Właściwości; OK bez zmian nie powinno oznaczać mapy jako zmienionej.
2. Zmień HP/atak/obronę/widzenie, anuluj, sprawdź brak zmian. Zatwierdź i sprawdź Ctrl+Z/Ctrl+Y. Test many wykonaj na magu, sprawdź wartości w grze po rozpoczęciu mapy.
3. Wpisz HP większe niż jawne maks. HP, sprawdź odmowę bez modyfikacji mapy. Przywróć dziedziczenie, zapisz kopię i otwórz ponownie. Zweryfikuj zachowanie pliku źródłowego.
4. Wybierz obiekt rozszerzony lub nazwany: okno ma pozostać tylko do odczytu. Testy automatyczne obejmują surowe bajty, flagi, odczyt WMP, undo/redo i granice pól dialogu; GUI i efekty w grze wymagają testu na Windows.
