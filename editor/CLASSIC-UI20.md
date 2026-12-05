# Classic UI 20 – atak i patrolowanie

Baza UI19: d401c814dd1489aabf9b6f1a265badd8b93aa480; CI w toku przy rozpoczęciu. Nie publikować.

Mapa → Nowy wyzwalacz: zaznaczone jednostki otrzymują natywny rozkaz WMP 18 (PATROL=7, ATTACK=2). Patrol wskazuje prostokąt celu, atak konkretny istniejący obiekt wybrany według ID, klasy i właściciela. Nie zmieniano AI ani pathfindingu. Wybór celu nie obejmuje własnego oddziału. Walidacja referencji, granic, parser, usuwanie i timer. Akcja respektuje zwykłe zasady silnika; cel ataku powinien nadal istnieć podczas wykonania. Historyczny interpreter może przy brakującym celu przejść do attack_ground w (0,0); wymaga weryfikacji i ewentualnego zabezpieczenia przed publikacją. Nie gwarantujemy wykonania rozkazu przez każdą klasę jednostki.

Testy: roundtrip obu rozkazów, zachowanie innych akcji, odrzucanie złych ID, formularz. Test ręczny: patrol pojedynczej jednostki i oddziału, atak na wroga, cel zniszczony wcześniej, jednostki niezdolne do ataku, zapis/odczyt WMP. Następne: cykliczne fale.
