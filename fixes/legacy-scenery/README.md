# OpenTzar Legacy GPU TEST3 – widoczność dekoracji terenu

Baza: 0011a815a5f015c41f79925848495783ac90c853 (sprawdzona poprawka brzegu).
Tylko OpenGL: drzewa, ich cienie i klify z danych terenu są grupowane
w bloki. Renderer pomija bloki poza kamerą. Granice uwzględniają pełny
obraz drzewa i jego cień, a nie tylko pole, na którym stoi. Drzewa po
ścięciu zachowują własną widoczność. Mgła, woda, jednostki i zapisy nie
są zmieniane.

Próba porównawcza na tej samej mapie Prawdziwy świat: użyj tego samego miejsca,
zoomu i ustawień w wersji Coast Fix i tej wersji, przez 30 sekund na każdej.
Rozpakuj do oddzielnych kopii Legacy GPU TEST3. Nową wersję uruchom przez
START_SCENERY_FIX.cmd. Po pomiarze sprawdź drzewa, cienie i klify przy ruchu
kamery oraz przy zmianie zoomu (brak znikania na krawędzi). Przy testowaniu
ścinania drzew pień nie może zniknąć ani wrócić po przesunięciu kamery.
Wynik w FPS_TEST3_RENDER.log; sesja ma nagłówek SCENERY FIX.
Powrót: uruchom niezmienioną kopię Coast Fix.
