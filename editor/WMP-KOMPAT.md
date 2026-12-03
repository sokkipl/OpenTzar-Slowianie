# Standard zgodności WMP w OpenTzarze

Odzyskana baza edytora Astry to 894831bc314cb65af1d84e01c2ecf719e1405c7d, z poprawkami myszy i czcionki TEST03. Rejestr i czytnik należą do silnika. Kod launchera tej gałęzi startuje grę z opcją `--editor`. Wydanie testowe używa osobnego profilu Test/UserData.

## Identyfikatory

Indeks klasy WMP, numer nacji i numer instancji na mapie oznaczają różne rzeczy. Zachowujemy 158 historycznych pozycji klas, również wycofane, i 21 pozycji oryginalnej tablicy zaklęć. Zmiana kolejności powoduje błąd testu. Nowe pozycje dopisujemy na końcu. Nacje 1–4 to Europa, Arabia, Azja i Słowianie. Stare mapy mogą mieć kilka instancji o tym samym ID. Edycja odwołująca się do niejednoznacznej instancji musi zakończyć się komunikatem.

Rejestr odczytuje Mods/*/scenery.json. Pole data_epoch domyślnie wynosi 1. Podnosimy je przy złamaniu zgodności danych. Wymiana grafiki, dźwięku lub balansu nie wymaga podniesienia wersji. Mody mają unikatowe ID. Obiekty scenerii zachowują klucz otm_MOD_OBIEKT. Nacja ma trwały klucz MOD:NACJA, jawny slot 5–254, listę klas i jawny zestaw reguł bazowych. Ten wariant obsługuje nacje z istniejącymi klasami silnika. Przykład zawiera editor/test-mods/Survey. Kolizja slotów lub identyfikatorów blokuje ładowanie. Wycofanych slotów i kluczy nie przydzielamy ponownie.

## Odczyt i migracja

Oryginalny WMP otwiera się bez manifestu. Przy zapisie do nowego pliku silnik dodaje opentzar.compat.json do głównego katalogu HPFS. Wersja 1 przechowuje wymagane wersje danych modów i przypisania slotów nacji. Gra i edytor używają tego samego walidatora. Nowsza nieobsługiwana wersja, brak zależności albo zmiana przypisania slotu kończą się błędem. Oryginalny plik pozostaje dostępny. Zapis weryfikuje ponowny odczyt i odmawia zastąpienia istniejącej ścieżki. Skrypty, dyplomacja, ustawienia graczy i nierozpoznane elementy archiwum są zachowywane. Nieznana klasa rekordu uniemożliwia edycję. Starsze binaria wydane przed powstaniem manifestu nie potrafią sprawdzić jego wersji.

## Statystyki na mapie

Przesunięcia dotyczą ładunku rekordu obiektu. Reguły pochodzą z world.rs, game.rs, simulation.rs i world/starting.rs złożonego silnika.

| Pole | Przesunięcie | Reguła silnika |
| --- | --- | --- |
| HP / maks. HP | 18 / 20 | Dla jednostek i budynków zero lub odpowiednio flaga 0x40 / 0x80 oznacza balans. |
| Atak / obrona | 22 / 24 | Zero lub odpowiednio 0x100 / 0x200 oznacza balans. |
| Widzenie | 26 | 255 oznacza aktualną wartość klasy, 0 oznacza 5, inne wartości są jawne. |
| Poziom | 28 | Wartość instancji, wpływa na premie. |
| Mana / maks. mana | 36 / 38 | Zero lub 0x800 oznacza wyliczenie wartości przez silnik. Przedmioty magiczne mają także własny wariant. |

Nowe jednostki i budynki wstawione narzędziem edytora zapisują natywne flagi dziedziczenia i wartość 255 dla widzenia. Istniejące rekordy zachowują flagi i wartości autora, również gdy jawna wartość jest równa dawnemu balansowi. Zasięg ataku i odporność pochodzą z tabel klas. Nie zgadujemy po wartości statystyki, czy autor chciał ją przypiąć.

## Warunek wydania

Uruchomić workflow wmp-compat, testy edytora na Windows, mapę referencyjną z niestandardowymi statystykami, skryptami, regułą i dodatkowym nieznanym plikiem, odczyt rozdziału z kontenera kampanii oraz test Survey z brakującym i niezgodnym modem. Przed promocją na główny kanał sprawdzić również na czystej instalacji GOG działanie paska i start mapy oraz rzeczywistej kampanii. Publiczna promocja wymaga akceptacji. Zadanie kompilacji ma wyłącznie odczyt. Po przejściu testów osobne zadanie udostępnia jeden ZIP x64 jako testowe prerelease z własnym tagiem, poza kanałami launchera.

Archiwum legacy-scenario-v0.wmp jest syntetycznym, zamrożonym WMP testowym z tej gałęzi. Służy do sprawdzania danych, a nie do rozgrywki. Survey.wmp w paczce służy do testu w grze.
