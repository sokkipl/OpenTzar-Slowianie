# HYBRID-TEST02 — lot jednostki lądowej

Eksperyment na odseparowanej gałęzi, nie instalować jako publicznej aktualizacji.
Baza: źródła składane zgodnie z workflow TEST20.3.

## Jak sprawdzić w grze (po zielonej kompilacji)

1. Pobierz artefakt HYBRID-TEST02-Windows-x64 z GitHub Actions i rozpakuj w osobnym katalogu.
2. Uruchom OpenTzar.exe z własną legalną instalacją Tzara.
3. Na mapie z wodą, drzewami i murami wyszkol europejskiego piechura (footman).
4. Zatrzymaj go. Pierwszy przycisk rozkazów (ikona ruchu, etykieta LOT - 60 s) uruchamia lot. W czasie lotu tooltip pokazuje LOT AKTYWNY i pozostałe sekundy. Przycisk postawy działa normalnie.
5. Prawym przyciskiem wydaj rozkaz ruchu za przeszkodę albo nad wodę.
6. Sprawdź sytuacje z tabeli. Do testu używaj pojedynczego piechura.

| Test | Oczekiwany wynik |
|---|---|
| Ruch przed aktywacją | Normalna jednostka lądowa |
| Lot nad wodą/murem/lasem | Przejście na warstwie 0 |
| Powtórne użycie podczas lotu | Odmowa, licznik nie resetuje się |
| Koniec nad wolnym lądem | Powrót do warstwy 1 bez utraty tożsamości |
| Koniec nad zajętym lądem | Najbliższe wolne pole do 5 kratek, deterministycznie |
| Brak wolnego miejsca | Śmierć |
| Koniec nad wodą, nawet blisko brzegu | Śmierć bez ratowania |
| Dwóch lotników ląduje jednocześnie | Nie zajmują tego samego pola |
| Zapis i odczyt w trakcie lotu | Zachowanie terminu końca, sprawdzić w grze |
| Zwykłe jednostki | Normalne kolizje i rozkazy |

Most uznajemy na tym etapie za powierzchnię lądową, jeśli pozwala na lądowanie. 
Odległość to pierścienie Chebysheva (włącznie z przekątną), remis: wiersz, kolumna.
Zachowana grafika piechura: brak animacji lotu, dedykowanej grafiki ikony i cooldownu. Licznik w opisie przycisku jest dodany.
Test dotyczy tylko lotu; pływanie i przejścia brzegowe wymagają oddzielnej integracji.
Kompilacja i testy algorytmu nie zastępują testów gry na Windows.

Jeżeli lot nie działa: prześlij hybrid-test02.log z katalogu uruchomienia gry. REQUEST oznacza wywołanie rozkazu, ACTIVE oznacza zmianę warstwy na 0, EXPIRE oznacza wynik końca lotu. Brak pliku wskazuje, że rozkaz nie dotarł do adaptera lub katalog jest niezapisywalny.
