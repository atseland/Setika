//! Flyttall som brøker med liten nevner (kjedebrøk), og tallrekker som små hele tall.

/// `v` som brøk `(teller, nevner)` med nevner høyst `max_denominator` og avvik høyst
/// `tolerance` (relativt for `|v| > 1`). `None` når det ikke finnes noen slik brøk.
pub fn rational(v: f64, max_denominator: i64, tolerance: f64) -> Option<(i64, i64)> {
    if !v.is_finite() || v.abs() > 1e12 {
        return None;
    }
    let tolerance = tolerance * v.abs().max(1.0);
    // Kjedebrøken gir de beste tilnærmingene i stigende nevner.
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut x = v;
    for _ in 0..40 {
        let a = x.floor();
        if a.abs() > 1e12 {
            return None;
        }
        let h = (a as i64).checked_mul(h1)?.checked_add(h0)?;
        let k = (a as i64).checked_mul(k1)?.checked_add(k0)?;
        if k > max_denominator {
            return None;
        }
        (h0, h1, k0, k1) = (h1, h, k1, k);
        if (h as f64 / k as f64 - v).abs() <= tolerance {
            return Some((h, k));
        }
        x = 1.0 / (x - a);
        if !x.is_finite() {
            return None;
        }
    }
    None
}

/// Største felles divisor (alltid ikke-negativ).
fn divisor(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { divisor(b, a % b) }
}

/// Tallene skalert så de blir små hele tall når forholdene mellom dem er brøker (se [`rational`]),
/// ellers så det første tallet som ikke er null, blir ett. Tall under 1e-12 av det største regnes
/// som null. Det første tallet som ikke er null, er positivt.
pub fn scale_to_integers(q: [f64; 6], max_denominator: i64, tolerance: f64) -> [f64; 6] {
    let largest = q.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let Some(pivot) = q.iter().copied().find(|v| v.abs() > 1e-12 * largest) else { return q };
    let ratios = q.map(|v| if v.abs() <= 1e-12 * largest { 0.0 } else { v / pivot });
    let whole = || -> Option<[f64; 6]> {
        let parts = ratios.map(|v| rational(v, max_denominator, tolerance));
        let mut multiple = 1i64;
        for part in &parts {
            let (_, k) = (*part)?;
            multiple = multiple.checked_mul(k / divisor(multiple, k))?;
            (multiple <= max_denominator).then_some(())?;
        }
        let mut out = [0i64; 6];
        for (slot, part) in out.iter_mut().zip(parts) {
            let (h, k) = part?;
            *slot = h.checked_mul(multiple / k)?;
        }
        let common = out.iter().fold(0, |g, v| divisor(g, *v)).max(1);
        Some(out.map(|v| (v / common) as f64))
    };
    whole().unwrap_or(ratios)
}
