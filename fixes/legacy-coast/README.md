# OpenTzar Legacy GPU TEST3: poprawka aktualizacji brzegu

Baza: Legacy GPU TEST3 Render DIAG, commit f91a8be2047e34c88dd9f97f7d5e6aaa59d27836.
Tylko OpenGL: nie odświeżamy siatek animowanego brzegu poza widokiem kamery
ani nie wysyłamy drugi raz siatki z tymi samymi współrzędnymi tekstury.
Po przesunięciu kamery siatka dostaje bieżącą klatkę animacji. Tempo i wygląd
animacji, zasoby gry, symulacja, edytor i launcher pozostają bez zmian.

Rozpakuj do nowej kopii działającego Legacy GPU TEST3. Uruchom START_COAST_FIX.cmd.
Na Dużej losowej mapie przez 30 sekund nie ruszaj kamerą (porównanie z wcześniejszym
wynikiem 3,1 FPS), następnie przewiń widok nad wodę i sprawdź animację brzegu.
Odeślij FPS_TEST3_RENDER.log i informację, czy po przewinięciu brzeg animuje się normalnie.
Powrót: uruchom grę ze starego, niezmienionego folderu.

Wersja testowa. Wpływ na FPS Intel HD 4400 nie jest jeszcze potwierdzony.
