# OpenTzar • TEST30 i TEST31

Wersja laboratoryjna dla Windows x64 z WebView2 Runtime. Pobierz pełny artefakt OpenTzar-TEST30-V6, rozpakuj do osobnego katalogu i uruchom OpenTzar-TEST30.exe. Nie nadpisuj katalogu launchera. W Ustawieniach wskaż własny folder oryginalnego Tzara i zapisz. Program nie instaluje aktualizacji ani skrótów. Ustawienia, powtórki i konta trafiają do %LOCALAPPDATA%\OpenTzar\Player-TEST30.

## Pierwsze wejście

1. Wybierz Lobby i Nowe konto. Na serwerze lokalnym użyj fikcyjnego adresu z końcówką .test i osobnego testowego hasła o długości co najmniej 15 znaków. Wybierz Wyślij kod i Odczytaj kod testowy. Tryb lokalny zapisuje kody do lokalnego pliku i nie wysyła poczty.
2. Ustaw nację i format. Do prywatnego pokoju wpisz przed utworzeniem hasło złożone z 12–48 liter ASCII, cyfr, łączników lub podkreśleń. Możesz wysłać zaproszenie przez listę pokoi. Od dwóch osób gospodarz może dodać boty w zwykłym pokoju. Dla pary przeciwko komputerom ustaw obu ludzi w drużynie I i obu botów w drużynie II.
3. Kliknij Gotowy. Przy pełnym składzie i zgodzie graczy launcher wywoła klienta. Gra i serwer korzystają z lokalnych danych użytkownika. Dołączenie do kolejki lub TV otwiera okno gry. W razie potrzeby przywróć okno launchera i przerwij połączenie. Po awarii klienta wybierz Wróć do meczu w ciągu 60 sekund.
4. W Rankingu dowódców otwórz Moje wyniki, aby przesłać lokalną powtórkę scenariusza lub kampanii do weryfikacji. Ranking bitewny obejmuje wyłącznie mecze rankingowe. W TV Tzar mecze rankingowe mają 5 minut opóźnienia.

## Sieć

Domyślnie działa wyłącznie lokalny serwer TLS na komputerze uruchamiającym launcher. Nie łączy on automatycznie różnych komputerów. Do prywatnego testu wielu stanowisk użyj wspólnego serwera testowego z zaufanym certyfikatem. Ustaw na wszystkich klientach OT11_HOST na nazwę hosta z portem i OT11_CA na pełną ścieżkę do zaufanego pliku PEM. Serwer potrzebuje własnych danych gry wskazanych przez OT13_SOURCE i zgodnego verify13 obok pliku serwera. Nie udostępniaj klucza prywatnego, katalogu Service ani skrzynki testowej. Nie wystawiaj trybu lokalnego do internetu.
