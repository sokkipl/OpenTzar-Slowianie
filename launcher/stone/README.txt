OpenTzar Launcher 0.3 — Windows x64 / .NET Framework 4.8

USER
- Rozpakuj pierwszą zweryfikowaną i podpisaną paczkę do wybranego folderu.
- Launcher tworzy skrót OpenTzar na pulpicie do uruchomionej wersji.
- Aktualizuj -> Sprawdź launcher: wyświetla aktualną i dostępną wersję.
- Aktualizuj launcher: po potwierdzeniu pobiera podpisaną aktualizację, sprawdza
  pliki, instaluje nową wersję osobno i uruchamia ją ponownie.
- W razie błędu nie usuwa poprzedniej wersji. Nie wyłącza zabezpieczeń Windows.
- Gra, zapisy, ustawienia, skórki i aktualizacje gry pozostają niezależne.

RELEASE SECURITY
- GitHub Actions buduje WYŁĄCZNIE niepodpisanego kandydata do audytu.
- Microsoft Defender był niedostępny na hostowanym runnerze. Brak skanu nie
  jest wynikiem pozytywnym. Nie publikuj kandydata ani wydania 0.2.
- Na zaufanej maszynie Windows z aktywnym Defenderem oraz zaufanym certyfikatem
  podpisywania kodu uruchom Prepare-SignedRelease.ps1 z kandydatem.
  Certyfikat i klucz prywatny pozostają poza repozytorium i logami.
- Zgłoś końcową podpisaną paczkę do Microsoft Security Intelligence; publikuj
  wyłącznie dokładnie ten sprawdzony plik. Nie odblokowuj wykrytych plików.
- Do publicznego wydania launcher-vX.Y dodaj OpenTzar_Launcher_X.Y.zip.
  Następnie do launcher-self-channel dodaj launcher.json i launcher.json.p7s.
  Nie nadpisuj istniejących wersjonowanych ZIP-ów. Przy zmianie certyfikatu
  użytkownik musi jednorazowo ręcznie zainstalować nową zaufaną wersję.
- Klient wymaga ważnego podpisu Authenticode bieżącej i nowej wersji, podpisu
  CMS manifestu tym samym certyfikatem, SHA-256 całej paczki i każdego pliku.
  Niezgodność, brak podpisu lub blokada zabezpieczeń przerywa instalację.
- Pierwsze wydanie 0.3 musi być podpisane, inaczej aktualizacja zostanie
  bezpiecznie odrzucona. Nie ma trybu pomijania weryfikacji.
