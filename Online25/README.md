# TEST25 – multiplayer i weryfikacja wyników

Zmiany są na gałęzi `test/online-25-verify`. Workflow testowe korzystają z wydania 1.7.5 wyłącznie do odczytu zasobów. Nie aktualizują launchera.

## Jak odczytać wyniki

- `native25.yml` uruchamia osiem niezależnych serwerów i pełne symulacje klientów bez grafiki. Grupy 0–3 prowadzą po jednym meczu 1v1, 2v2 i 3v3. Grupy 4–7 prowadzą po jednym 4v4. Łącznie 80 graczy i 40 widzów. Wspólny czas to najwcześniejszy koniec minus najpóźniejszy start z wpisów `UTC24`.
- `central25.yml` obciąża jeden serwer z weryfikatorami, najpierw na 1 vCPU, następnie na 2 vCPU. Te same 80 sesji graczy odtwarza zarejestrowane wcześniej rozkazy i sumy kontrolne. Każdy format korzysta z jednej bitwy wzorcowej. 40 widzów sprawdza otrzymane strumienie względem graczy. Połączenia TLS biegną przez lokalną sieć testową z opóźnieniem. Oba warianty mają 2 GiB RAM. Wartość CPU w CSV odnosi się do jednego rdzenia, więc przy dwóch limit to 200%.
- `parity25.yml` buduje silnik z poprawkami i bez nich. Porównuje bajt po bajcie rozkazy, 610 sum kontrolnych na format, liczbę trafień i wynik końcowy. Zachowuje kontrole zgodności ruchu i wyboru celów.
- Wszystkie bitwy używają map 256 × 256 generowanych w silniku, testowych parametrów jednostek, 64 żołnierzy na gracza na starcie i uzupełnień. Test nie mierzy płynności renderowania ani warunków sieci domowej.

## Wynik oczekujący

Klient zgłasza obsługę `Pending25` w głosie końcowym. Dopiero po zgodnym głosowaniu wszystkich graczy, przy obsłudze komunikatu przez cały skład i trwającej ponad sekundę weryfikacji, serwer może zwolnić miejsca i zwrócić `[-25]`. W menu pojawia się „Wynik w trakcie weryfikacji”. Gracz może rozpocząć nową grę. Serwer przyznaje punkty dopiero po pozytywnej weryfikacji i zapisaniu rezultatu. Niepotwierdzony wynik nie zmienia Elo. Status oczekiwania jest komunikatem po bitwie. Ostateczny zapis można sprawdzić w historii.

Limit to 12 weryfikacji na żywo i 2 współdzielone miejsca na powtórki. Po zapełnieniu limitu 16 odłączonych zadań kolejne mecze czekają na wynik w dotychczasowym trybie. Zadania oczekujące nie są trwałą kolejką odporną na restart serwera.

## Pomiary

`RETURN25` mierzy czas do odpowiedzi dla klienta. `FINAL25` obejmuje końcową weryfikację i zapis. `COST25` podaje średnie nanosekundy na krok w czterech wybranych funkcjach, kolejno odświeżanie widoku, odświeżanie siatki ruchu, ruch jednostek i wyszukiwanie celu. Profil nie obejmuje całego czasu symulacji. `p95_ack` w próbie natywnej obejmuje przetwarzanie po stronie klienta.
