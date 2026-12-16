//! Newtons metode for et kvadratisk likningssystem, fra et rutenett av startpunkter.

use crate::linear::solve_dense;

/// Startverdier for hver ukjent.
const SEEDS: [f64; 6] = [0.5, -0.7, 2.1, -3.3, 7.9, -11.0];
/// Flest løsninger som samles opp.
const MAX_SOLUTIONS: usize = 20;
/// Flest steg fra ett startpunkt. En rot av høy orden gir bare lineær konvergens, og trenger mange.
const STEPS: usize = 200;
/// Et steg er lite når det ikke flytter noen ukjent mer enn dette (relativt).
const SMALL_STEP: f64 = 1e-11;
/// Resten er liten når hver likning er under dette, regnet mot størrelsen den hadde i startpunktet.
const SMALL_RESIDUAL: f64 = 1e-12;
/// Punkter som ligger nærmere hverandre enn dette (relativt) regnes som samme løsning: en
/// flerdobbel rot gir bare punkter innenfor nøyaktigheten til den numeriske deriverte.
const SAME_POINT: f64 = 1e-6;

/// Løsningene søket finner av `eval(p) = 0`, med `n` ukjente og `n` likninger, sortert.
///
/// Et punkt godtas bare når Newton har konvergert: det siste steget er lite og hver likning er
/// nær null i forhold til størrelsen i startpunktet. At resten alene er liten, er ikke nok:
/// en linje like utenfor en sirkel gir en rest nær null også der det ikke finnes noe punkt.
pub fn newton_system<E>(
    n: usize,
    eval: impl Fn(&[f64]) -> Result<Vec<f64>, E>,
) -> Result<Vec<Vec<f64>>, E> {
    let mut found: Vec<Vec<f64>> = Vec::new();
    for index in 0..SEEDS.len().pow(n as u32) {
        let mut p: Vec<f64> =
            (0..n).map(|i| SEEDS[index / SEEDS.len().pow(i as u32) % SEEDS.len()]).collect();
        let scale: Vec<f64> = eval(&p)?.iter().map(|v| v.abs().max(f64::MIN_POSITIVE)).collect();
        let mut converged = false;
        for _ in 0..STEPS {
            let value = eval(&p)?;
            let mut jacobian = vec![vec![0.0; n + 1]; n];
            for k in 0..n {
                let h = 1e-7 * p[k].abs().max(1.0);
                let mut q = p.clone();
                q[k] += h;
                let moved = eval(&q)?;
                for i in 0..n {
                    jacobian[i][k] = (moved[i] - value[i]) / h;
                }
            }
            for i in 0..n {
                jacobian[i][n] = value[i];
                // Samme steg, men et rotpunkt av høy orden (`(x - 1)^4`) har en Jacobi så liten
                // at elimineringen regner den som singulær lenge før roten er funnet.
                let size = jacobian[i][..n].iter().fold(0.0, |m: f64, v| m.max(v.abs()));
                if size > 0.0 && size.is_finite() {
                    jacobian[i].iter_mut().for_each(|v| *v /= size);
                }
            }
            let Some(step) = solve_dense(jacobian) else { break };
            let before = p.clone();
            for k in 0..n {
                p[k] -= step[k];
            }
            if !p.iter().all(|v| v.is_finite()) {
                break;
            }
            if p.iter().zip(&before).all(|(a, b)| (a - b).abs() <= SMALL_STEP * a.abs().max(1.0)) {
                converged = true;
                break;
            }
        }
        if !converged {
            continue;
        }
        let rest = eval(&p)?;
        if !rest.iter().zip(&scale).all(|(v, s)| v.abs() <= SMALL_RESIDUAL * s) {
            continue;
        }
        let new = !found
            .iter()
            .any(|q| q.iter().zip(&p).all(|(a, b)| (a - b).abs() <= SAME_POINT * a.abs().max(1.0)));
        if new && found.len() < MAX_SOLUTIONS {
            found.push(p);
        }
    }
    found.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Ok(found)
}
