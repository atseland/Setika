//! Linjeforenkling (Douglas–Peucker) av polylinjer, regnet i skjermens piksler.

/// Grenser for forenklingen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// Største avstand (piksler) fra et punkt som tas ut, til linjen som blir igjen.
    pub tolerance_px: f64,
    /// Forenklingen gjøres i vinduer med så mange punkter, så tiden vokser lineært med punktene
    /// også for kurver som svinger fram og tilbake.
    pub window: usize,
    /// Hvor mye kortere (piksler) polylinjen høyst blir, så et strekmønster langs den ikke
    /// forskyves synlig.
    pub max_shorter_px: f64,
}

/// Tar ut punkter som ligger innenfor `limits.tolerance_px` fra linjen mellom naboene. `kx` og `ky`
/// er piksler per enhet på hver akse. Endepunktene og minst ett punkt til beholdes, og
/// punktene som står igjen, er uendret og i samme rekkefølge. Krever minst to punkter.
pub fn simplify_polyline(points: &[[f64; 2]], kx: f64, ky: f64, limits: &Limits) -> Vec<[f64; 2]> {
    let px: Vec<(f64, f64)> = points.iter().map(|p| (p[0] * kx, p[1] * ky)).collect();
    let last = points.len() - 1;
    let mut keep = vec![false; points.len()];
    let mut stack = Vec::new();
    let length = |indices: &mut dyn Iterator<Item = usize>| {
        let mut previous = indices.next();
        let mut sum = 0.0;
        for i in indices {
            sum += previous.map_or(0.0, |p| (px[i].0 - px[p].0).hypot(px[i].1 - px[p].1));
            previous = Some(i);
        }
        sum
    };
    let mut shortened = 0.0;
    for start in (0..last).step_by(limits.window - 1) {
        let end = (start + limits.window - 1).min(last);
        stack.push((start, end));
        split(&px, &mut stack, &mut keep, limits.tolerance_px);
        // Strekmønsteret følger lengden langs linjen: blir den kortere (en kurve som svinger
        // tettere enn toleransen), beholdes vinduet som det er.
        let lost = length(&mut (start..=end)) - length(&mut (start..=end).filter(|&i| keep[i]));
        if shortened + lost > limits.max_shorter_px {
            keep[start..=end].fill(true);
        } else {
            shortened += lost;
        }
    }
    // Midtpunktet beholdes, og de to halvdelene sjekkes på nytt, så også de nye linjestykkene er
    // innenfor toleransen.
    let middle = last / 2;
    if keep.iter().filter(|k| **k).count() == 2 {
        stack.push((0, middle));
        stack.push((middle, last));
        split(&px, &mut stack, &mut keep, limits.tolerance_px);
    }
    points.iter().zip(keep).filter_map(|(p, k)| k.then_some(*p)).collect()
}

/// Douglas–Peucker på stykkene i `stack`: endene beholdes, og et stykke deles ved punktet lengst
/// fra linjen mellom endene så lenge det ligger mer enn `tolerance` unna.
fn split(px: &[(f64, f64)], stack: &mut Vec<(usize, usize)>, keep: &mut [bool], tolerance: f64) {
    while let Some((a, b)) = stack.pop() {
        keep[a] = true;
        keep[b] = true;
        let farthest = (a + 1..b)
            .map(|i| (segment_distance(px[i], px[a], px[b]), i))
            .max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((distance, i)) = farthest
            && (distance > tolerance || distance.is_nan())
        {
            stack.push((a, i));
            stack.push((i, b));
        }
    }
}

/// Avstanden fra `p` til linjestykket `a`–`b`.
pub fn segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let d = (b.0 - a.0, b.1 - a.1);
    let len2 = d.0 * d.0 + d.1 * d.1;
    let t = if len2 > 0.0 {
        (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * d.0).hypot(p.1 - a.1 - t * d.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Limits = Limits { tolerance_px: 0.05, window: 256, max_shorter_px: 0.25 };

    /// Utdata fra den gamle forenklingen i api-laget (`draw.rs`), skrevet før den flyttet.
    #[test]
    fn simplification_matches_the_old_output() {
        let (kx, ky) = (50.0, 50.0);
        let sine: Vec<[f64; 2]> =
            (0..=900).map(|i| [f64::from(i) * 0.01, (f64::from(i) * 0.01).sin() * 3.0]).collect();
        let line: Vec<[f64; 2]> =
            (0..=500).map(|i| [f64::from(i) * 0.02, 1.0 + f64::from(i) * 0.01]).collect();
        let wobble: Vec<[f64; 2]> = (0..=300)
            .map(|i| [f64::from(i) * 0.01, if i % 2 == 0 { 0.0 } else { 0.001 }])
            .collect();
        let parabola: Vec<[f64; 2]> = (-300..=300)
            .map(|i| [f64::from(i) * 0.02, (f64::from(i) * 0.02).powi(2) / 4.0])
            .collect();
        let nan: Vec<[f64; 2]> = vec![[0.0, 0.0], [1.0, f64::NAN], [2.0, 0.0], [3.0, 1.0]];
        let mut out = String::new();
        for (name, p) in [
            ("sine", &sine),
            ("line", &line),
            ("wobble", &wobble),
            ("parabola", &parabola),
            ("nan", &nan),
        ] {
            let kept = simplify_polyline(p, kx, ky, &LIMITS);
            out += &format!("{name} {} {kept:?}\n", kept.len());
        }
        assert_eq!(out, include_str!("../tests/simplify_snapshot.txt"));
    }

    #[test]
    fn a_straight_line_keeps_the_ends_and_a_middle_point() {
        let line: Vec<[f64; 2]> = (0..=10).map(|i| [f64::from(i), f64::from(i)]).collect();
        let kept = simplify_polyline(&line, 10.0, 10.0, &LIMITS);
        assert_eq!(kept, vec![[0.0, 0.0], [5.0, 5.0], [10.0, 10.0]]);
    }
}
