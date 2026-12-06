# OpenTzar editor RC1 — zamrożenie zakresu i odbiór
Baza Dialog Pack 05: 96eacb75a4ffdc48d5f67e64c927f5d91ed25786 (CI success).
Ekwipunek startowy: Edycja → Ekwipunek startowy. Najpierw postaw jednostkę i przedmiot (miecz/łuk/tarcza, mikstura lub księga), zaznacz jednostkę, przypisz zgodny przedmiot. W grze przedmiot zostaje podniesiony przed pierwszym działaniem gracza, z natywnymi regułami accepts, pojemności i premii. Przedmiot pozostaje widoczny jako osobny obiekt w edytorze. Usuń przypisanie, aby zwolnić przedmiot. Kopiowanie wyposażonej jednostki dołącza przypisane przedmioty i zmienia ID powiązań; usuwanie powiązanych obiektów bez wcześniejszego odpięcia jest chronione. Format OpenTzara: człon <stem>.otinventory, nagłówek OTINV1 i pary u16; nie nadpisuje nieznanych pól WMP. Nie gwarantujemy obsługi tej nowej funkcji w zamkniętym TzarEdit 1999. Nie dotyczy wczytywania zapisanej rozgrywki, losowych map ani scenariusza z odtworzeniem sił startowych. Przenoszenie ekwipunku między misjami pozostaje poza natywnym carry-over.
Skrypty oryginalnych map: edycja treści potwierdzonych rekordów Message (z zachowaniem tytułu i obrazu) oraz literalnych Delay w sekundach. Zachowujemy ID akcji i wszystkie pozostałe bajty rekordu. Wyrażenia dynamiczne, nieznane typy i pełna edycja zależności oryginalnych skryptów pozostają chronione; nie deklarujemy stuprocentowej zgodności ze wszystkimi funkcjami klasycznego edytora.

## Kryteria akceptacji RC1
1. Windows CI: pełna kompilacja, testy regresji, kontrola zasobów. Brak błędów; raport SHA i wynik.
2. Czysta instalacja GOG bez modów: otwarcie oryginalnego WMP, zapis kopii, ponowne otwarcie, gra. Nie zmieniaj oryginału.
3. Instalacja ze Słowianami: wszystkie cztery nacje, katalog obiektów, teren, budynki, jednostki, przedmioty; mapy z brakującym modem powinny zostać odrzucone czytelnym komunikatem.
4. Schowek: pojedynczy obiekt, 50 i 500 jednostek, całe miasto, las, wyposażona jednostka. Ctrl+C/V, zielony/czerwony podgląd, ESC/PPM, kolizje, undo/redo, zachowanie danych i świeże ID.
5. Scenariusz: dyplomacja, AI i zakazy technologii, wieloakcyjny wyzwalacz, opóźnienie, posiłki, zniszczenie grupy, dialog z dwoma odpowiedziami, BMP/WAV/MIDI. Test oryginalnej mapy z zachowanym tytułem komunikatu.
6. Bohater: poziom, nazwa, portrety, wyposażenie początkowe, rzeczywiste premie po rozpoczęciu; odłożenie przedmiotu, zapis/odczyt gry bez ponownego nadania ekwipunku.
7. WCM: trzy misje A→B→C, poprawny dostęp startowy, zachowanie nazwy/HP/poziomu bohatera w kolejnej misji, zakończenie kampanii.
8. Test regresji gry: rekrutacja, pathfinding, szyki (tylko jeżeli obecne w sprawdzanej bazie; w przeciwnym razie oddzielna integracja z aktualnym buildem), wydajność, brak zmian w zapisach. Nie nadpisywać produkcji ani publicznego launchera.
9. Akceptacja ręczna: brak błędów blokujących zapis, utraty danych lub uruchomienia gry. Inne ograniczenia jawnie udokumentowane. Nie publikować przed zgodą prowadzącego projekt.

Wszystkie zmiany zapisane w osobnej gałęzi dev/editor-rc1. RC1 oznacza kandydata, nie wydanie publiczne. Wymaga kompilacji oraz testu praktycznego na właściwych zasobach.
