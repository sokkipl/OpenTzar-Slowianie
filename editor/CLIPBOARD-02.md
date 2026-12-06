# Clipboard 02 – kopiowanie na mapach ze skryptami

Baza Clipboard01: 48584baeedff5f47a1721ffad3e44944f179180c. Zachowano wszystkie dotychczasowe skróty, układ grupy i podgląd sprite'ów.

Wklejanie do map z kanonicznymi wyzwalaczami OpenTzara jest dozwolone. Natywny parser sprawdza wszystkie reguły, warunki i akcje; nieznane lub niekanoniczne skrypty oraz mapy z rozszerzeniami obiektów, dialogami lub dźwiękami nadal są blokowane. Nie kopiujemy samych wyzwalaczy. Kopie mają nowe ID, przydzielane z wyłączeniem wszystkich istniejących ID i ID jawnie wymienionych w skryptach (nawet jeśli obiekt nie istnieje). Oryginalne rekordy events/actions/rules pozostają identyczne bajtowo, a odczytany przez silnik skrypt jest porównywany przed zatwierdzeniem operacji.

Test automatyczny: mapa trzech jednostek z wyzwalaczem zniszczenia nieistniejącego #4; kopie otrzymują #5 i #6, #4 nie powstaje, skrypt nie zmienia się, cofnięcie przywraca dokładne bajty. Test ręczny: utwórz wyzwalacz zniszczenia obiektu, skopiuj ten obiekt; zniszcz kopię i oryginał w oddzielnych uruchomieniach. Tylko oryginał ma aktywować wyzwalacz. Powtórz z rozkazem ataku i celem misji w WMP włączonej do WCM. Zapis/odczyt i Ctrl+Z/Ctrl+Y. Nie publikować przed zaliczeniem testów.

Nadal: limit 4096 elementów, schowek tylko w otwartym dokumencie, powyżej 128 elementów pełna kontrola kolizji po kliknięciu, specjalne rekordy przedmiotów/bohaterów wymagają dodatkowej analizy. Nie zmieniano main, launchera, pathfindingu ani publicznych aktualizacji.
