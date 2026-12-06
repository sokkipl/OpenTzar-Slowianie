# Trigger Chain 01 – kilka akcji w jednej regule

Baza Clipboard02: 44d6f2a61500f32cfc0f80a5406dc27d2cd2a0f3. Osobna gałąź testowa.

Mapa → Nowy wyzwalacz: utwórz warunek i pierwszą akcję. Mapa → Dodaj akcję do wyzwalacza: wybierz regułę, następnie nową akcję. Warunek i ewentualne opóźnienie pozostają te same. Kolejne akcje wykonywane w kolejności dodawania przez natywny interpreter WMP. Limit 16 właściwych akcji. Zwycięstwo, porażka lub przejście do następnej mapy muszą być na końcu. Cykliczne posiłki pozostają pojedynczą akcją z Delay i KeepRule. Nie kopiujemy wyzwalaczy ze schowka.

Edycja czasu, komunikatów i usuwanie całej sekwencji obsługiwane. W tym kandydacie edycja posiłków i automatyczna konwersja zwycięstwa na przejście w edytorze kampanii pozostają dostępne dla reguł jednoakcyjnych; dla sekwencji użyj bezpośrednio akcji przejścia jako ostatniej. Jeszcze bez zmiany kolejności i usuwania pojedynczego kroku. Zakończenie celu w oddzielnej regule. Nieznane skrypty chronione przed modyfikacją. Ctrl+Z cofa każdą operację dodania akcji. Zachowano ochronę ID schowka także dla wszystkich kroków sekwencji.

Testy: opóźnienie 15 s, komunikat, zmiana właściciela, rozkaz ataku, zwycięstwo; sprawdzenie kolejności natywnych rekordów, wszystkich zarezerwowanych ID, zmiany czasu i usunięcia bez naruszenia innej reguły. Odrzucenie 17. akcji, dodawania po zakończeniu i do cyklicznej reguły. Ręcznie sprawdzić sekwencję komunikat → zmiana dyplomacji → posiłki, zdarzenie obszarowe, cofanie, zapis/odczyt i rzeczywistą kolejność wykonania. Nie publikować przed testami.
