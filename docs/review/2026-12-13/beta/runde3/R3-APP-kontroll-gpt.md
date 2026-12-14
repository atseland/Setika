VERDICT: CLEAN. Nei, jeg fant ingen konkret regresjon fra main i vanlig bruk ved kodegjennomgang av sikkerhetskopier, gjenoppretting, dobbeltklikk eller formellinja.
MacOS-resten fantes på main: «Ikke lagre» etter et nytt Finder-dobbeltklikk kan fortsatt slette gjenopprettet arbeid og sikkerhetskopien.
Kanttilfelle: To Windows-vinduer som lagrer samme fil nesten samtidig, kan begge passere diskkontrollen før den første skriver (host.rs:302–313).
Kanttilfelle: Ved samtidig oppstart kan den ene prosessen midlertidig låse alle foreldreløse kopier, slik at neste kopi først tilbys ved ny oppstart (recovery.rs:257–303).
Mindre funn: Etter «Gjenopprett» må en annen fil som startet appen, dobbeltklikkes på nytt.
Ikke verifisert: Windows-kompilering, NSIS og faktisk vinduslukking. Jeg fant ingen synlig kompileringsfeil i de endrede cfg-grenene.