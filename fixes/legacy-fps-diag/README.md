# OpenTzar Legacy GPU TEST3 FPS DIAG

Paczka pomiarowa dla Windows x64, bez zmian mechaniki i renderera.
Rozpakuj do **kopii** działającej instalacji Legacy GPU TEST3 (z dotychczasowymi zasobami i DLL). Nie podmieniaj starego EXE ani nie rozpakowuj do oryginalnego Tzara.
Uruchom `START_FPS_DIAG.cmd`. Na tej samej rozdzielczości, rendererze i ustawieniach rozegraj po 30 sekund na mapach Małej, Średniej i Dużej (ta sama liczba graczy i typ terenu). Nie otwieraj menu i nie przełączaj okna podczas pomiaru. Prześlij tylko `FPS_TEST3.log` oraz kolejność map. Log dopisuje kolejne sesje, więc do czystego pomiaru można go wcześniej odłożyć do kopii.

Każdy wiersz po około 3 sekundach podaje bok mapy w polach, FPS, liczbę wywołań oraz czas klatki, symulacji, mgły i odbudowy minimapy. Czas mgły **zawiera się** w czasie symulacji; nie należy ich sumować. Czas całej klatki uwzględnia m.in. czekanie i nie jest pomiarem czasu samej karty graficznej. Brak wywołań w oknie widać jako `n=0`.
