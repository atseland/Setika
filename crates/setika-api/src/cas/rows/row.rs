//! Raden slik den skrives (`Row`) og feilen ved å tolke den (`RowError`). Eier ikke hva raden betyr: det
//! gjør `reading`, `locals` og `compute`.

use crate::CasMode;
use setika_doc::Interpretation;
use setika_expr::Message;
use setika_expr::Span;
use setika_geo::{Construction, ObjectId};

/// En CAS-rad slik den skrives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub input: String,
    pub mode: CasMode,
    /// Objektet raden vises som i grafikken. Raden holder id-en, ikke navnet, så et nytt objekt
    /// som får navnet etter et slettet eller omdøpt objekt, ikke tas over av raden. Mangler raden et
    /// navn, er objektet tatt ut av figuren til den er rettet ([`Construction::rest`]), og raden
    /// viser ingenting.
    pub graphics: Option<ObjectId>,
    /// Valget mellom definisjon og likning for `a = 3`; uten valg gjelder `reading`.
    pub interpretation: Option<Interpretation>,
    /// Svaret står i den andre formen enn dokumentets svarform.
    pub flipped: bool,
    /// Eleven har bedt om å se et langt svar eksakt ([`crate::result::long`], D81).
    pub long_exact: bool,
    /// Kommandoen (Løs, Faktoriser …) raden hadde før den ble beholdt med knappen (✓, D337), så
    /// neste klikk regner den ut igjen. Bare satt når `mode` er `Keep`.
    pub kept_from: Option<CasMode>,
    /// Elevens valg om raden er med i besvarelsen (●/○); `None` gir regelen i
    /// [`crate::assignments::answers::included_by_rule`].
    pub included: Option<bool>,
    /// Gliderne raden eier («Lag glidere», G1, brukerens valg 2026-12-14): bare raden og grafen den
    /// viser følger dem, og de går med raden. Navnene i raden (`a`) står for dem i grafen
    /// ([`super::source::graphics_source`]); i alle andre rader er `a` fortsatt et fritt navn.
    pub sliders: Vec<RowSlider>,
    /// Motoren skjulte objektet fordi raden ble skrevet om til noe som ikke gir det (E131, E40 (7)):
    /// når raden rettes, vises det igjen. Et objekt eleven selv har skjult, står skjult.
    pub hidden_by_engine: bool,
    /// Raden er skjult med øyet, og eleven hadde da alt skjult disse av objektene teksten laget i
    /// tillegg ([`super::groups::companion_number`]): de står skjult når raden vises igjen (#182).
    pub hidden_companions: Vec<usize>,
    /// #48 (D379): utregningen avviste definisjonen (`M = (A + C)/2` gir
    /// `cas.notPoint`), så raden eier ikke navnet, som en rad teksten gjør til en feil
    /// ([`super::locals::fails_as_written`]). Settes og fjernes bare av `Session::settle_refusals`
    /// etter utregningen; en rad som skrives om, begynner uten.
    pub refused: bool,
}

/// En glider en rad eier: navnet slik raden skriver det, og tall-objektet (med et skjult navn)
/// som holder verdien.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RowSlider {
    pub name: String,
    pub id: ObjectId,
}

impl Row {
    /// Objektet raden viser, hvis det finnes. Et deloppgavemerke viser ingenting, selv når det
    /// holder på et skjult objekt fra definisjonen det ble skrevet over ([`Row::parked`]).
    pub(crate) fn object<'c>(&self, c: &'c Construction) -> Option<&'c setika_geo::GeoObject> {
        self.shown_id().and_then(|id| c.get(id))
    }

    /// Id-en til objektet raden viser; `None` for et deloppgavemerke.
    pub(crate) fn shown_id(&self) -> Option<ObjectId> {
        self.graphics.filter(|_| !self.is_marker())
    }

    /// Er raden et deloppgavemerke (`b)`)?
    pub(crate) fn is_marker(&self) -> bool {
        crate::assignments::subtasks::marker(&self.input).is_some()
    }

    /// Objektet et merke holder skjult: definisjonen raden var før den ble et merke, som andre
    /// objekter bygger på. Skrives raden tilbake til samme navn, tar den objektet igjen (review
    /// F2); ellers ville det skjulte objektet holdt navnet.
    pub(crate) fn parked(&self) -> Option<ObjectId> {
        self.graphics.filter(|_| self.is_marker())
    }

    /// Navnet på objektet raden viser, hvis det finnes.
    pub(crate) fn shown_name<'c>(&self, c: &'c Construction) -> Option<&'c str> {
        self.object(c).map(|o| o.name.as_str())
    }

    /// Viser raden objektet `name`?
    pub(super) fn shows(&self, c: &Construction, name: &str) -> bool {
        self.shown_name(c) == Some(name)
    }
}

/// Feil ved tolkning av en CAS-rad, med posisjon i byte.
pub(crate) struct RowError {
    pub error: Message,
    pub span: Span,
}

impl RowError {
    pub(super) fn whole(text: &str, error: Message) -> Self {
        RowError { error, span: Span::new(0, text.len()) }
    }
}
