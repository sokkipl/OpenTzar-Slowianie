# HYBRID-TEST01 — lot jednostki lądowej

Eksperyment na odseparowanej gałęzi, nie instalować jako publicznej aktualizacji.
Baza: źródła składane zgodnie z workflow TEST20.3.

## Jak sprawdzić w grze (po zielonej kompilacji)

1. Pobierz artefakt HYBRID-TEST01-Windows-x64 z GitHub Actions i rozpakuj w osobnym katalogu.
2. Uruchom OpenTzar.exe z własną legalną instalacją Tzara.
3. Na mapie z wodą, drzewami i murami wyszkol europejskiego piechura (footman).
4. Zatrzymaj go. Przycisk postawy "Stand ground / Utrzymaj pozycję" w tej eksperymentalnej wersji uruchamia lot na 60 sekund czasu symulacji.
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
Zachowana grafika piechura: brak animacji lotu, nowej ikony, licznika HUD i cooldownu.
Test dotyczy tylko lotu; pływanie i przejścia brzegowe wymagają oddzielnej integracji.
Kompilacja i testy algorytmu nie zastępują testów gry na Windows.
