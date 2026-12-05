# OpenTzar Campaign02 – finalny kandydat zakresu czterech zadań

Baza Campaign01: 0c359fdc197f50125bb486d8f2f6097d2094ffc4. Bez zmian main, launchera i aktualizacji publicznych.

1. Dyplomacja: początkowa macierz WMP 8×8, relacje, współdzielona wizja, zasoby, jednostki, wspólne zwycięstwo na przekątnej. Zmiana wzajemna lub kierunkowa. Dla skryptów poprawione wysokie bity ofert zgodnie z merge_relation w silniku, potwierdzone w diagnostyce 47581490490. Dodano test faktycznego negocjowania stosunków. Dwie oferty dla sojuszu.
2. Funkcje skryptowe: LoadMap, istnienie obiektu, porażka/zwycięstwo gracza, status cannot_win/cannot_lose, niszczenie obiektów i blokowanie/odblokowanie jednostek. Współpracują z dotychczasowymi wyzwalaczami i bezpiecznym usuwaniem. Nie jest to dowolny edytor wszystkich wyrażeń i wieloakcyjnych reguł.
3. Audyt: CLASSIC-PARITY.md – dokumentacja oryginalnego edytora i porównanie kodu; nie test wizualny obu aplikacji.
4. Edytor kampanii: CAMPAIGN-01.md. Natywne WCM, import i eksport WMP, opisy, misje startowe, kolejność indeksu, przejścia po zwycięstwie, walidacja grafu, katalog gry i stabilne ID. Test z dwiema mapami WMP w jednym WCM, prawdziwa akcja LoadMap w zagnieżdżonej mapie oraz niezmienione źródło.

Bramka wydania: pełny workflow Windows, paczka testowa, test ręczny dyplomacji i rzeczywiste przejście dwóch misji w grze, test starej mapy i mapy z modami. Brak ręcznego potwierdzenia nie może być zastąpiony samą kompilacją. Nie publikować automatycznie.
