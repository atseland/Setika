//! Utsnittet i grafikkfeltet: grensesnittet utfører dem, bare i planet.

use super::*;

pub(super) const ENTRIES: &[Entry] = &[
    command(
        Category::Geometry,
        &["ZoomInn", "ZoomIn"],
        &[f(KF, &[]), f(KF, &["Faktor"])],
        [
            "Zoomer inn i grafikkfeltet, med faktor 1.4 hvis ingen faktor er oppgitt. Skrevet på en ny rad endrer kommandoen utsnittet, og det kommer ingen ny rad.",
            "Zoomar inn i grafikkfeltet, med faktor 1.4 viss ingen faktor er oppgitt. Skriven på ei ny rad endrar kommandoen utsnittet, og det kjem inga ny rad.",
            "Zooms in on the graphics view, by a factor of 1.4 if none is given. Typed on a new row, the command changes the view and adds no row.",
        ],
        &[ex(KF, "ZoomInn()"), ex(KF, "ZoomInn(2)")],
    )
    .interface(),
    command(
        Category::Geometry,
        &["ZoomUt", "ZoomOut"],
        &[f(KF, &[]), f(KF, &["Faktor"])],
        [
            "Zoomer ut av grafikkfeltet, med faktor 1.4 hvis ingen faktor er oppgitt. Skrevet på en ny rad endrer kommandoen utsnittet, og det kommer ingen ny rad.",
            "Zoomar ut av grafikkfeltet, med faktor 1.4 viss ingen faktor er oppgitt. Skriven på ei ny rad endrar kommandoen utsnittet, og det kjem inga ny rad.",
            "Zooms out of the graphics view, by a factor of 1.4 if none is given. Typed on a new row, the command changes the view and adds no row.",
        ],
        &[ex(KF, "ZoomUt()"), ex(KF, "ZoomUt(2)")],
    )
    .interface(),
    command(
        Category::Geometry,
        &["Vinduoppsett", "SetView"],
        &[f(KF, &[]), f(KF, &["x-min", "x-maks", "y-min", "y-maks"])],
        [
            "Gir grafikkfeltet et nytt utsnitt: x-grensene og y-grensene. Uten tall gjenopprettes standardutsnittet. Er forholdet x:y låst til 1:1 (standard), tilpasses utsnittet vinduet, så ett av områdene kan bli større; uten låsen i innstillingene for grafikken får du nøyaktig disse grensene. Skrevet på en ny rad endrer kommandoen utsnittet, og det kommer ingen ny rad.",
            "Gjev grafikkfeltet eit nytt utsnitt: x-grensene og y-grensene. Utan tal blir standardutsnittet gjenoppretta. Er forholdet x:y låst til 1:1 (standard), blir utsnittet tilpassa vindauget, så eitt av områda kan bli større; utan låsen i innstillingane for grafikken får du nøyaktig desse grensene. Skriven på ei ny rad endrar kommandoen utsnittet, og det kjem inga ny rad.",
            "Gives the graphics view a new window: the x bounds and the y bounds. With no numbers the default window is restored. If the x:y ratio is locked to 1:1 (the default), the window is fitted to the view, so one of the ranges may come out larger; with the lock off in the graphics settings you get exactly these bounds. Typed on a new row, the command changes the view and adds no row.",
        ],
        &[ex(KF, "Vinduoppsett()"), ex(KF, "Vinduoppsett(-5, 5, -2, 8)")],
    )
    .interface(),
];
