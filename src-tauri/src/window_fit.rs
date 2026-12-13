//! Startvinduets størrelse ut fra skjermen (beta-review L1-C-01).
//!
//! `tauri.conf.json` gir 1200 × 780. Det er høyere enn arbeidsområdet på en lærer-PC med
//! 1366 × 768 (ca. 728 px etter oppgavelinja) eller 1920 × 1080 med 150 % skalering (ca. 688 px),
//! og da havner inntastingsfeltet nederst under oppgavelinja. Vi leser arbeidsområdet (skjermen
//! uten oppgavelinje og menylinje) og gjør vinduet mindre når det ikke får plass.

/// Plass som tittellinje, ramme og skygge tar utenfor innerflaten (logiske px). Windows 11 har ca.
/// 32 px tittellinje og en ramme på 1 til 8 px; macOS har ca. 28 px tittellinje. Litt over er
/// bedre enn litt under: et vindu som er litt for lite, kan læreren trekke større.
pub const CHROME: (f64, f64) = (16.0, 56.0);

/// Startvinduet når konfigurasjonens størrelse ikke passer: innerflate og minste innerflate, i
/// logiske px.
#[derive(Debug, PartialEq)]
pub struct Fit {
    pub inner: (f64, f64),
    pub min: (f64, f64),
}

/// Innerflaten (logiske px) som skal brukes. `None` betyr at størrelsen fra konfigurasjonen passer
/// og ikke røres.
///
/// `work` er arbeidsområdet i logiske px. Hele vinduet, med tittellinje og ramme, skal alltid få
/// plass i arbeidsområdet. Er arbeidsområdet mindre enn `min` pluss rammen (1366 × 768 ved 150 %
/// gir ca. 911 × 480), senkes også minstestørrelsen til det som får plass; ellers ville
/// inntastingsfeltet nederst havnet under oppgavelinja.
pub fn fitted_inner_size(wanted: (f64, f64), min: (f64, f64), work: (f64, f64)) -> Option<Fit> {
    let room = ((work.0 - CHROME.0).max(1.0), (work.1 - CHROME.1).max(1.0));
    let min = (min.0.min(room.0), min.1.min(room.1));
    let inner = (wanted.0.min(room.0).max(min.0), wanted.1.min(room.1).max(min.1));
    // Vinduet gjøres bare mindre, aldri større enn konfigurasjonen ber om.
    let inner = (inner.0.min(wanted.0), inner.1.min(wanted.1));
    (inner != wanted).then_some(Fit { inner, min })
}

#[cfg(test)]
mod tests {
    use super::{CHROME, Fit, fitted_inner_size};

    const WANTED: (f64, f64) = (1200.0, 780.0);
    const MIN: (f64, f64) = (720.0, 480.0);

    fn inner(work: (f64, f64)) -> (f64, f64) {
        fitted_inner_size(WANTED, MIN, work).unwrap().inner
    }

    #[test]
    fn stor_skjerm_beholder_konfigurasjonen() {
        assert_eq!(fitted_inner_size(WANTED, MIN, (2560.0, 1400.0)), None);
        assert_eq!(fitted_inner_size(WANTED, MIN, (1920.0, 1040.0)), None);
    }

    #[test]
    fn full_hd_med_150_prosent_og_oppgavelinje() {
        // 1920 × 1080 ved 150 %: 1280 × 688 logiske px etter oppgavelinja på 48 fysiske px.
        let (w, h) = inner((1280.0, 688.0));
        assert_eq!(w, 1200.0);
        assert!(h <= 688.0 - 40.0, "innerflaten må ha plass til tittellinja: {h}");
        assert!(h >= 600.0, "ikke mindre enn nødvendig: {h}");
    }

    #[test]
    fn bærbar_1366_ved_100_prosent() {
        let (w, h) = inner((1366.0, 728.0));
        assert_eq!(w, 1200.0);
        assert!(h <= 728.0 - 40.0);
    }

    #[test]
    fn begge_retninger_kan_krympe() {
        assert_eq!(inner((1000.0, 600.0)), (984.0, 544.0));
    }

    #[test]
    fn hele_vinduet_får_plass_ved_1366_og_150_prosent() {
        // 1366 × 768 ved 150 %: arbeidsområdet er ca. 911 × 480. Minstehøyden senkes, så også
        // tittellinja får plass.
        let fit = fitted_inner_size(WANTED, MIN, (911.0, 480.0)).unwrap();
        assert_eq!(fit, Fit { inner: (895.0, 424.0), min: (720.0, 424.0) });
        assert!(fit.inner.1 + CHROME.1 <= 480.0);
    }

    #[test]
    fn minste_størrelse_holder_når_skjermen_har_plass() {
        assert_eq!(fitted_inner_size(WANTED, MIN, (1000.0, 600.0)).unwrap().min, MIN);
        assert_eq!(fitted_inner_size(WANTED, MIN, (500.0, 300.0)).unwrap().inner, (484.0, 244.0));
    }

    #[test]
    fn aldri_større_enn_konfigurasjonen() {
        // En konfigurasjon som er mindre enn minimum, forstørres ikke.
        assert_eq!(fitted_inner_size((600.0, 400.0), MIN, (2000.0, 1000.0)), None);
    }
}
