# Audyt funkcjonalny względem TzarEdit i TzarCampaign (1999)

Źródło: oryginalna instrukcja TZAR Editor Manual, rozdziały 1–15, w szczególności 9.5 (dyplomacja), 13 (reguły), 15 (kampanie). https://games.opiums.eu/v/%D0%9E%D0%B3%D0%BD%D1%91%D0%BC%20%D0%B8%20%D0%BC%D0%B5%D1%87%D0%BE%D0%BC/Tzar%20The%20Burden%20of%20the%20Crown%20-%20Editor%20Manual.pdf
Zestawienie na podstawie kodu gałęzi Campaign01 i instrukcji, nie porównanie działających aplikacji na żywo. Status „kod” nie oznacza potwierdzenia ręcznego.

| Funkcja | OpenTzar | Pozostało |
|---|---|---|
| Otwieranie, tworzenie i zapis map | WMP, zapis kopii i weryfikacja | Test na prawdziwych mapach społeczności, oryginalny zamknięty czytnik |
| Menu, katalog, minimapa, przesuwanie, zoom | Implementacja klasyczna | Porównanie wyglądu i zachowania w Windows, pełna swoboda dokowania |
| Teren, jednostki, budynki, przedmioty | Podstawowa edycja i rejestr nacji/modów | Wszystkie specjalistyczne pędzle i typy przedmiotów, test zasobów |
| Właściwości obiektów | Podstawowe statystyki, grupa, undo | Pełne nazwy, portrety, wszystkie flagi i przedmioty, bezpieczna edycja przy obcych skryptach |
| Królestwa | Ogólne, zasoby, część ustawień scenariusza, początkowa dyplomacja z współdzieleniem wizji/zasobów/jednostek i zwycięstwem | Pełna technologia i AI |
| Warunki reguł | Start, opóźnienie, zniszczenie obiektu, jednostka/grupa w obszarze, cykliczne posiłki, istnienie obiektu, porażka/zwycięstwo gracza | Selektor według typu/liczności, wejście do transportu, pełne wyrażenia |
| Akcje reguł | Komunikat, win/lose, posiłki, ruch, atak, patrol, właściciel, cel misji, dyplomacja, LoadMap, status gracza, zniszczenie obiektu, blokowanie/odblokowanie jednostek, Delay i KeepRule | Pozostałe natywne akcje, wieloakcyjne reguły, swobodna kolejność i edycja |
| Skrypty obcych map | Odczyt i zachowanie danych | Pełna edycja; ograniczenia celowo chronią oryginalne skrypty |
| Zasoby użytkownika, rozmowy, dźwięk | Zachowanie istniejących danych | Edycja obrazów/dźwięków/rozmów, nie deklarować parytetu |
| Kampania WCM | Kod importu/eksportu, opisy, START, indeks, linki, katalog gry | Testy WCM, ręczny przebieg dwóch misji, pełna kompatybilność istniejących WCM, klasyczne dwie zakładki |

Priorytet wydania: pełny przebieg Windows i WMP/WCM, kompatybilność modów, poprawki krytyczne; nie ogłaszać stuprocentowego parytetu. Brakująca funkcja nie jest automatycznie wymagana do pierwszej stabilnej wersji, ale powinna zostać ujęta na dalszej liście. Publiczny kanał pozostaje bez zmian.
