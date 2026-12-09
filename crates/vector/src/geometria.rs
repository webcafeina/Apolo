//! Puntos y operaciones de vectores en el plano.

pub type P = (f64, f64);

pub fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}
pub fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}
pub fn mul(a: P, k: f64) -> P {
    (a.0 * k, a.1 * k)
}
pub fn dot(a: P, b: P) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
pub fn len(a: P) -> f64 {
    dot(a, a).sqrt()
}
pub fn norm(a: P) -> P {
    let l = len(a).max(1e-12);
    (a.0 / l, a.1 / l)
}
pub fn dist(a: P, b: P) -> f64 {
    len(sub(a, b))
}

/// Área con signo de un polígono cerrado.
pub fn area(p: &[P]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}

/// Área (sin signo) de una forma ajustada: las cúbicas, muestreadas en ocho puntos.
pub fn area_forma(f: &crate::modelo::Forma) -> f64 {
    use crate::modelo::Forma;
    match f {
        Forma::Circulo { r, .. } => std::f64::consts::PI * r * r,
        Forma::Elipse { rx, ry, .. } => std::f64::consts::PI * rx * ry,
        Forma::Tramos(_) => area(&puntos_forma(f)).abs(),
    }
}

/// El contorno de una forma como polígono: cada cúbica en 8 tramos, cada recta en 4; el círculo y la elipse, en 32.
pub fn puntos_forma(f: &crate::modelo::Forma) -> Vec<P> {
    use crate::modelo::{Forma, Tramo};
    let vuelta = |c: P, rx: f64, ry: f64, ang: f64| -> Vec<P> {
        let (s, co) = ang.sin_cos();
        (0..32)
            .map(|k| {
                let a = k as f64 / 32.0 * std::f64::consts::TAU;
                let (x, y) = (rx * a.cos(), ry * a.sin());
                (c.0 + x * co - y * s, c.1 + x * s + y * co)
            })
            .collect()
    };
    match *f {
        Forma::Circulo { c, r } => vuelta(c, r, r, 0.0),
        Forma::Elipse { c, rx, ry, ang } => vuelta(c, rx, ry, ang),
        Forma::Tramos(ref t) => {
            let mut p = Vec::new();
            for s in t {
                match *s {
                    // La recta también en trozos: con solo su arranque, `desvio` no veía una recta larga que
                    // cruzaba el ojo de una «e» de 10 px, porque sus dos extremos sí caían sobre el contorno.
                    Tramo::Linea(a, b) => {
                        for k in 0..4 {
                            let u = k as f64 / 4.0;
                            p.push((a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u));
                        }
                    }
                    Tramo::Cubica(a, b, c, d) => {
                        for k in 0..8 {
                            let u = k as f64 / 8.0;
                            let v = 1.0 - u;
                            let w = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
                            p.push((
                                w[0] * a.0 + w[1] * b.0 + w[2] * c.0 + w[3] * d.0,
                                w[0] * a.1 + w[1] * b.1 + w[2] * c.1 + w[3] * d.1,
                            ));
                        }
                    }
                }
            }
            p
        }
    }
}

/// Si el polígono cerrado `p` se corta a sí mismo (dos lados no contiguos que se cruzan).
pub fn se_cruza(p: &[P]) -> bool {
    let n = p.len();
    if n < 4 {
        return false;
    }
    let cruzan = |a: P, b: P, c: P, d: P| {
        let o = |p: P, q: P, r: P| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
        let (d1, d2, d3, d4) = (o(c, d, a), o(c, d, b), o(a, b, c), o(a, b, d));
        d1 * d2 < 0.0 && d3 * d4 < 0.0
    };
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        for j in i + 2..n {
            if (j + 1) % n == i {
                continue;
            }
            if cruzan(a, b, p[j], p[(j + 1) % n]) {
                return true;
            }
        }
    }
    false
}

/// Lo más que se aleja un punto de `p` del polígono cerrado `lazo`.
pub fn desvio(p: &[P], lazo: &[P]) -> f64 {
    let n = lazo.len();
    p.iter()
        .map(|&q| {
            (0..n)
                .map(|i| {
                    let (a, b) = (lazo[i], lazo[(i + 1) % n]);
                    let ab = sub(b, a);
                    let l2 = ab.0 * ab.0 + ab.1 * ab.1;
                    let t = if l2 > 0.0 {
                        (((q.0 - a.0) * ab.0 + (q.1 - a.1) * ab.1) / l2).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let r = add(a, mul(ab, t));
                    (q.0 - r.0).powi(2) + (q.1 - r.1).powi(2)
                })
                .fold(f64::MAX, f64::min)
        })
        .fold(0.0, f64::max)
        .sqrt()
}

/// Cruce de las rectas a0→a1 y b0→b1 (infinitas).
pub fn cruce(a0: P, a1: P, b0: P, b1: P) -> Option<P> {
    let (r, s) = (sub(a1, a0), sub(b1, b0));
    let den = r.0 * s.1 - r.1 * s.0;
    if den.abs() < 1e-9 {
        return None;
    }
    let t = ((b0.0 - a0.0) * s.1 - (b0.1 - a0.1) * s.0) / den;
    Some(add(a0, mul(r, t)))
}
