# OpenTzar Legacy GPU TEST3: zbędne aktualizacje HUD i mgły

Baza: 0011a815a5f015c41f79925848495783ac90c853 (Coast Fix).
W OpenGL identyczne piksele interfejsu i miękkiej mgły nie powodują ponownego
wysłania całej tekstury. Klasyczna mgła nie oznacza niezmienionych pozycji
i widoczności jako zmienionych. Wszystkie zmiany pikseli, rozmiaru lub
próbkowania HUD są wciąż przesyłane. Scenery Fix nie jest częścią tej paczki.

Porównanie: kopia działającego Coast Fixa, rozpakuj ZIP do niej i uruchom
START_COAST_FIX.cmd, potem START_UPLOAD_FIX.cmd. Na Prawdziwym świecie
odczekaj 30 sekund w tym samym ujęciu i zoomie w każdej wersji. W nowej
wersji sprawdź po przewinięciu i po zaznaczeniu jednostki, czy mgła
i panel normalnie się odświeżają. W obu sesjach pomiary dopisywane
do jednego FPS_TEST3_RENDER.log. W razie problemu wróć do starego folderu.
Zysk FPS niepotwierdzony do testu na fizycznym Intel HD 4400.
