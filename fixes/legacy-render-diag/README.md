# OpenTzar Legacy GPU TEST3 Render DIAG

Windows x64. To druga paczka pomiarowa, bez zmiany silnika, ustawień i renderera.
Rozpakuj do kopii działającego Legacy GPU TEST3 i uruchom START_RENDER_DIAG.cmd.
Na tej samej rozdzielczości, typie terenu i liczbie graczy odczekaj po 30 sekund na Małej, Średniej i Dużej mapie, bez przesuwania kamery i zmieniania okna. Zamknij grę i odeślij FPS_TEST3_RENDER.log; gra dopisuje kolejne sesje do pliku.

frame to realny odstęp klatek. app_main to pomiar od początku First do końca Last obejmujący m.in. symulację, scenę, miękką mgłę i ogranicznik FPS. stage scene sumuje czasy kilku systemów przygotowania obrazu. render_schedule obejmuje harmonogram renderowania, w tym render_system; render_system obejmuje render_graph. swap_acquire mierzy pobranie obrazu okna, queue_submit przekazanie komend, swap_present wywołanie prezentacji. Czasy są mierzone po stronie CPU, mogą zawierać czekanie i się nakładać. Nie są bezpośrednim pomiarem czasu GPU. Nie dodano synchronizacji GPU.
