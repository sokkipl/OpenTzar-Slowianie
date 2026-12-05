# Classic UI 15 – obszar posiłków myszą

Baza UI14: bdab3cbc2cc61f6ab083334cdedb4402f34bfb4b. CI poprzednich wersji niepotwierdzone podczas implementacji. Nie publikować.

Mapa → Zaznacz obszar posiłków: przeciągnij LPM między narożnikami, następnie otwórz Nowy wyzwalacz (posiłki) lub Edytuj posiłki. Złoty prostokąt wskazuje wybrane pola. Formularz otrzymuje współrzędne włącznie i pozwala je poprawić. Wybór jest jednorazowy i znika po otwarciu formularza; Esc/PPM anuluje aktywne zaznaczanie. Tryb nie przesuwa jednostek ani nie maluje terenu; podczas wyboru kamera jest zamrożona. Nowa mapa kasuje zaznaczenie.

Testy: kierunki przeciągania, pojedyncze pole, konwersja ekran–mapa przy powiększeniu, granice i przekazanie współrzędnych do formularza. Test ręczny: przeciągnij w czterech kierunkach, anuluj, wybierz obszar przy minimapie, utwórz i edytuj posiłki, sprawdź zapis oraz wykonanie w grze. Następne: dalsze warunki/akcje scenariusza i cykliczne fale; bez zmian produkcyjnych.
