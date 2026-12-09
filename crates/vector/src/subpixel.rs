//! Contornos por debajo del píxel (hipótesis central del banco).
//!
//! Cada píxel de borde se explica como mezcla de dos colores planos de su alrededor: c ≈ t·A + (1−t)·B.
//! Para cada capa (un conjunto de colores), la cobertura de un píxel es la parte de su mezcla que cae en
//! la capa: 1 dentro, 0 fuera y t en el borde. El contorno de la capa es la línea de nivel 0,5 de esa
//! cobertura, con «marching squares» sobre los centros de los píxeles: sus vértices caen entre píxeles,
//! donde el suavizado dice que estaba el borde de verdad. Es lo que Vectorizer.ai describe como colocar
//! los bordes «según los valores del suavizado».

use crate::imagen::Rgba;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Un hash de multiplicar y rotar (el de rustc, FxHash) para las aristas: el de la biblioteca estándar resiste
/// ataques que aquí no hay, y con la cuadrícula de subpíxeles era la mitad del tiempo.
#[derive(Default)]
struct Fx(u64);
impl Hasher for Fx {
    fn write(&mut self, b: &[u8]) {
        for &x in b {
            self.write_u64(x as u64);
        }
    }
    fn write_u8(&mut self, x: u8) {
        self.write_u64(x as u64);
    }
    fn write_i64(&mut self, x: i64) {
        self.write_u64(x as u64);
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}
type Rapido = BuildHasherDefault<Fx>;

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn f3(c: [u8; 3]) -> [f32; 3] {
    [c[0] as f32, c[1] as f32, c[2] as f32]
}

/// Por píxel: los dos colores de la paleta (índices) y la parte del primero.
#[derive(Clone, Copy)]
pub struct Mezcla {
    pub a: u16,
    pub b: u16,
    pub t: f32,
}

/// Hasta dónde (en píxeles) se busca un color que explique un píxel mal explicado en la primera pasada.
const RADIO_CERCA: i64 = 8;

pub fn mezclas(im: &Rgba, paleta: &[[u8; 3]], radio: i64) -> Vec<Mezcla> {
    let (w, h) = (im.ancho as i64, im.alto as i64);
    let pal: Vec<[f32; 3]> = paleta.iter().map(|c| f3(*c)).collect();
    let cercano = |c: [f32; 3]| {
        (0..pal.len())
            .min_by(|&i, &j| dist2(pal[i], c).total_cmp(&dist2(pal[j], c)))
            .unwrap_or(0) as u16
    };
    let mut plano: Vec<Option<u16>> = vec![None; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let c = im.color(x as u32, y as u32);
            let ok = im.alfa((y * w + x) as usize) == 255
                && (-1..=1).all(|dy| {
                    (-1..=1).all(|dx| {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx < 0 || ny < 0 || nx >= w || ny >= h {
                            return true;
                        }
                        let n = im.color(nx as u32, ny as u32);
                        im.alfa((ny * w + nx) as usize) == 255
                            && (0..3).all(|i| (n[i] as i32 - c[i] as i32).abs() <= 10)
                    })
                });
            if ok {
                plano[(y * w + x) as usize] = Some(cercano(f3(c)));
            }
        }
    }
    // El fondo: el color con más píxeles planos.
    let fondo: Option<u16> = {
        let mut c = vec![0usize; pal.len()];
        for k in plano.iter().flatten() {
            c[*k as usize] += 1;
        }
        (0..pal.len()).max_by_key(|&k| c[k]).map(|k| k as u16)
    };
    // Píxeles que son su color de la paleta (a menos de `PURO`), aunque no sean planos.
    let puro: Vec<Option<u16>> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            if im.alfa((y * w + x) as usize) < 255 {
                return None;
            }
            let c = f3(im.color(x as u32, y as u32));
            let k = cercano(c);
            (dist2(pal[k as usize], c) <= PURO * PURO).then_some(k)
        })
        .collect();
    // El fondo solo cuenta para el punto de abajo si de verdad lo es: la mitad de los píxeles planos, o más.
    let fondo_claro = fondo.filter(|&f| {
        let total = plano.iter().flatten().count();
        2 * plano.iter().filter(|k| **k == Some(f)).count() >= total
    });
    // El color de la paleta más parecido a cada píxel.
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if let Some(k) = plano[i] {
                out.push(Mezcla { a: k, b: k, t: 1.0 });
                continue;
            }
            let c = f3(im.color(x as u32, y as u32));
            let mut cand: Vec<u16> = Vec::new();
            for dy in -radio..=radio {
                for dx in -radio..=radio {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < h
                        && let Some(k) = plano[(ny * w + nx) as usize]
                        && !cand.contains(&k)
                    {
                        cand.push(k);
                    }
                }
            }
            // El color global más parecido siempre es candidato: en un trazo de 1 o 2 px de ancho no hay
            // ningún píxel plano de su color cerca, y sin esto el trazo desaparece.
            let propio = cercano(c);
            if !cand.contains(&propio) {
                cand.push(propio);
            }
            // El par (o el color solo) que mejor explica el píxel como mezcla.
            let (mut mejor, err) = elegir(&pal, &cand, c);
            // Mal explicado con lo de alrededor: el par con cualquier color de la paleta que lo explica casi
            // exacto. Dentro de un texto gris pequeño no hay fondo blanco plano a dos píxeles, el gris salía como
            // azul marino puro (a 70) y hacía del azul marino un degradado falso.
            // No si es fondo puro: son restos claros alrededor de una figura, y moverlos cambiaba el orden de
            // las capas (un halo en el brillo de los ojos de la cara sonriente).
            if err > MAL_EXPLICADO * MAL_EXPLICADO
                && !(mejor.a == mejor.b && Some(mejor.a) == fondo)
            {
                let n = cand.len();
                let mut otro = (f32::MAX, mejor);
                // Solo con colores que estén cerca de verdad (algún píxel suyo, puro, a `RADIO_CERCA`): con toda la
                // paleta siempre hay un par que «explica» cualquier cosa.
                let mut cerca: Vec<u16> = Vec::new();
                for dy in -RADIO_CERCA..=RADIO_CERCA {
                    for dx in -RADIO_CERCA..=RADIO_CERCA {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0
                            && ny >= 0
                            && nx < w
                            && ny < h
                            && let Some(k) = puro[(ny * w + nx) as usize]
                            && !cerca.contains(&k)
                        {
                            cerca.push(k);
                        }
                    }
                }
                // Muy mal explicado (un gris de 1 px como naranja puro, a 150, en una paleta de tres colores donde el
                // naranja gana al azul marino por poco): el par con cualquier color, no solo con los candidatos. Esos
                // falsos naranjas hacían del naranja un degradado que volvía gris el texto naranja.
                let todos: Vec<u16> = (0..pal.len() as u16).collect();
                let base: &[u16] = if err > MUY_MAL * MUY_MAL {
                    &todos
                } else {
                    &cand[..n]
                };
                for &kb in &cerca {
                    for &ka in base {
                        let (m, e) = elegir(&pal, &[ka, kb], c);
                        if e < otro.0 {
                            otro = (e, m);
                        }
                    }
                }
                if otro.0 <= EXACTO * EXACTO && otro.0 < 0.5 * err {
                    mejor = otro.1;
                }
            }
            // En el borde de una letra pequeña, entre los dos colores puros que tiene pegados (el blanco del fondo y
            // la tinta), sin ningún píxel plano cerca: el único candidato era el color más parecido (el turquesa
            // del degradado de otras letras, a 110 de un gris) y salían puntos de color dentro del texto.
            let err_ahora = elegir(&pal, &[mejor.a, mejor.b], c).1;
            if err_ahora > MAL_EXPLICADO * MAL_EXPLICADO
                && !(mejor.a == mejor.b && Some(mejor.a) == fondo)
            {
                let mut pegados: Vec<u16> = Vec::new();
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0
                            && ny >= 0
                            && nx < w
                            && ny < h
                            && let Some(k) = puro[(ny * w + nx) as usize]
                            && !pegados.contains(&k)
                        {
                            pegados.push(k);
                        }
                    }
                }
                let mut otro = (f32::MAX, mejor);
                for (j, &kb) in pegados.iter().enumerate() {
                    for &ka in &pegados[..j] {
                        let (m, e) = elegir(&pal, &[ka, kb], c);
                        if e < otro.0 {
                            otro = (e, m);
                        }
                    }
                }
                if otro.0 <= EXACTO * EXACTO && otro.0 < 0.5 * err_ahora {
                    mejor = otro.1;
                }
            }
            // El borde de una letra pequeña junto al fondo: un gris (40, 41, 42) del texto de Aldea salía como el
            // verde oscuro de la «a» grande, a 17, porque no había fondo plano a 2 px para hacer la pareja buena
            // (fondo y tinta, a 1). Si hay fondo puro a 3 px y el fondo con su mejor pareja de toda la paleta lo
            // explica casi exacto y diez veces mejor, se queda esa.
            if let Some(f) = fondo_claro {
                let ahora = elegir(&pal, &[mejor.a, mejor.b], c).1;
                let r = CERCA_FONDO;
                if ahora > MAL_SIN_FONDO * MAL_SIN_FONDO
                    && (-r..=r).any(|dy| {
                        (-r..=r).any(|dx| {
                            let (nx, ny) = (x + dx, y + dy);
                            nx >= 0
                                && ny >= 0
                                && nx < w
                                && ny < h
                                && puro[(ny * w + nx) as usize] == Some(f)
                        })
                    })
                {
                    let mut par = (f32::MAX, f);
                    for k in 0..pal.len() as u16 {
                        let e = elegir(&pal, &[f, k], c).1;
                        if e < par.0 {
                            par = (e, k);
                        }
                    }
                    let (m, e) = elegir(&pal, &[f, par.1], c);
                    if e <= EXACTO * EXACTO && e < MEJORA_FONDO * ahora {
                        mejor = m;
                    }
                }
            }
            out.push(mejor);
        }
    }
    out
}

/// El par de colores de `cand` (o el color solo) que mejor explica `c` como mezcla, y su error cuadrático.
fn elegir(pal: &[[f32; 3]], cand: &[u16], c: [f32; 3]) -> (Mezcla, f32) {
    let mut mejor = Mezcla {
        a: cand[0],
        b: cand[0],
        t: 1.0,
    };
    let mut err = dist2(pal[cand[0] as usize], c);
    for &k in cand {
        let e = dist2(pal[k as usize], c);
        if e < err {
            err = e;
            mejor = Mezcla { a: k, b: k, t: 1.0 };
        }
    }
    for (ia, &ka) in cand.iter().enumerate() {
        for &kb in &cand[ia + 1..] {
            let (pa, pb) = (pal[ka as usize], pal[kb as usize]);
            let d = [pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]];
            let n = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if n < 1.0 {
                continue;
            }
            let t = (((c[0] - pb[0]) * d[0] + (c[1] - pb[1]) * d[1] + (c[2] - pb[2]) * d[2]) / n)
                .clamp(0.0, 1.0);
            let m = [pb[0] + t * d[0], pb[1] + t * d[1], pb[2] + t * d[2]];
            let e = dist2(m, c);
            if e < err {
                err = e;
                mejor = Mezcla { a: ka, b: kb, t };
            }
        }
    }
    (mejor, err)
}

/// Lo mal que puede quedar explicado un píxel (distancia RGB) antes de buscarle otra mezcla en `afinar`.
const MAL_EXPLICADO: f32 = 25.0;

/// Lo cerca (distancia RGB) que tiene que estar un píxel de un color de la paleta para contar como muestra pura.
const PURO: f32 = 12.0;

/// Lo bien (distancia RGB) que tiene que explicar un píxel la mezcla con un color que no está alrededor.
const EXACTO: f32 = 10.0;
/// Error a partir del cual un píxel busca su par entre todos los colores de la paleta.
const MUY_MAL: f32 = 90.0;
/// Hasta dónde (px) se mira si hay fondo puro para explicar un píxel como fondo y otro color.
const CERCA_FONDO: i64 = 3;
/// Error a partir del cual un píxel junto al fondo prueba la pareja del fondo con toda la paleta.
const MAL_SIN_FONDO: f32 = 12.0;
/// Cuánto mejor (en error cuadrático) tiene que explicarlo esa pareja para quedarse.
const MEJORA_FONDO: f32 = 0.1;

/// Una segunda pasada sobre los píxeles mal explicados, ya decididos los degradados: se prueba también con el
/// color de cada vecino que es muestra pura de un color plano de la paleta (a menos de 12), aunque no sea plano
/// él mismo. El centro de un trazo fino (la punta de un rayo, un trazo de una silueta, una estrella pequeña) no
/// tiene píxeles planos, y el gris de su borde es mezcla de su color y el fondo; antes se explicaba con el color
/// plano más cercano, con un error de 40 o más. Solo se cambia si la mezcla nueva lo explica al menos el doble de
/// bien, y no se tocan los píxeles ni los colores de un degradado (`rellenos`): cambiar los bordes antes de
/// decidir los degradados alteraba qué colores se unían y deshacía el brillo del sol, y medir un píxel contra el
/// color de su degradado en ese punto reasignaba mal los bordes del brillo.
pub fn afinar(
    im: &Rgba,
    paleta: &[[u8; 3]],
    m: &mut [Mezcla],
    radio: i64,
    rellenos: &[Option<crate::modelo::Relleno>],
) -> usize {
    let (w, h) = (im.ancho as i64, im.alto as i64);
    let pal: Vec<[f32; 3]> = paleta.iter().map(|c| f3(*c)).collect();
    let libre =
        |k: u16| (k as usize) < pal.len() && rellenos.get(k as usize).is_none_or(|r| r.is_none());
    let puros: Vec<Option<u16>> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            if im.alfa((y * w + x) as usize) < 255 {
                return None;
            }
            let c = f3(im.color(x as u32, y as u32));
            let k = (0..pal.len())
                .filter(|&k| libre(k as u16))
                .min_by(|&i, &j| dist2(pal[i], c).total_cmp(&dist2(pal[j], c)))?;
            (dist2(pal[k], c) <= PURO * PURO).then_some(k as u16)
        })
        .collect();
    let mut cambiados = 0;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let actual = m[i];
            if im.alfa(i) < 255 || !libre(actual.a) || !libre(actual.b) {
                continue;
            }
            let c = f3(im.color(x as u32, y as u32));
            let mut cand = vec![actual.a];
            if actual.b != actual.a {
                cand.push(actual.b);
            }
            let (_, err) = elegir(&pal, &cand, c);
            if err <= MAL_EXPLICADO * MAL_EXPLICADO {
                continue;
            }
            let antes = cand.len();
            for dy in -radio..=radio {
                for dx in -radio..=radio {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0
                        && ny >= 0
                        && nx < w
                        && ny < h
                        && let Some(k) = puros[(ny * w + nx) as usize]
                        && !cand.contains(&k)
                    {
                        cand.push(k);
                    }
                }
            }
            // Y el color de la paleta que mejor lo explica mezclado con alguno de los que ya hay: el gris de una
            // línea fina entre crema y negro está más cerca de un rojo de la paleta que del negro, pero es negro a
            // medias, y el negro no tiene muestras puras cerca.
            {
                let n = cand.len();
                let mut mejor = (f32::MAX, 0u16);
                for kb in (0..pal.len() as u16).filter(|&k| libre(k) && !cand[..n].contains(&k)) {
                    for &ka in &cand[..n] {
                        let (_, e) = elegir(&pal, &[ka, kb], c);
                        if e < mejor.0 {
                            mejor = (e, kb);
                        }
                    }
                }
                // Solo si la mezcla lo explica casi exacto: en el borde de un degradado aproximado, cualquier color
                // lejano «explica» un poco mejor y el píxel acaba en una capa que no es la suya.
                if mejor.0 <= EXACTO * EXACTO && mejor.0 < 0.5 * err {
                    let (nueva, _) = elegir(&pal, &[cand.clone(), vec![mejor.1]].concat(), c);
                    m[i] = nueva;
                    cambiados += 1;
                    continue;
                }
            }
            if cand.len() == antes {
                continue;
            }
            let (nueva, e2) = elegir(&pal, &cand, c);
            if e2 < 0.5 * err {
                m[i] = nueva;
                cambiados += 1;
            }
        }
    }
    cambiados
}

/// Lo transparente como un color más, el `transparente` (que no se dibuja): un píxel transparente del todo
/// es solo eso, y uno a medias, mezcla de su color y el transparente con t = alfa, así que el contorno de una
/// figura sobre transparente sale por debajo del píxel como entre dos colores. Su color es el que tendría
/// opaco (se quita el blanco del aplanado).
pub fn transparencia(im: &Rgba, paleta: &[[u8; 3]], m: &mut [Mezcla], transparente: u16) {
    let pal: Vec<[f32; 3]> = paleta.iter().map(|c| f3(*c)).collect();
    for (i, x) in m.iter_mut().enumerate() {
        let a = im.alfa(i);
        if a == 255 {
            continue;
        }
        if a == 0 || pal.is_empty() {
            *x = Mezcla {
                a: transparente,
                b: transparente,
                t: 1.0,
            };
            continue;
        }
        let t = a as f32 / 255.0;
        let plano = f3(im.color(i as u32 % im.ancho, i as u32 / im.ancho));
        let c = plano.map(|v| ((v - 255.0 * (1.0 - t)) / t).clamp(0.0, 255.0));
        let k = (0..pal.len())
            .min_by(|&p, &q| dist2(pal[p], c).total_cmp(&dist2(pal[q], c)))
            .unwrap_or(0) as u16;
        *x = Mezcla {
            a: k,
            b: transparente,
            t,
        };
    }
}

/// Lo cerca que tiene que estar un color del segmento entre otros dos para contar como «entre ellos».
const ENTRE: f32 = 40.0;

/// Cuánto se retira la capa de debajo en el borde de la de encima: su línea de 0,5 pasa a donde la de encima
/// cubre el 90 % del píxel. Del todo (hasta 0) deja escalones que el ajuste copia nodo a nodo.
const RETRAER: f32 = 0.8;

/// Como `cobertura`, pero la capa (`propio` y todo lo de encima) no llega hasta los bordes que los colores de
/// encima tienen con lo de fuera: ahí la tapa el color de encima, y si llegara justo hasta el borde, el ajuste
/// de curvas de las dos capas no coincide y asoma un filo de la de abajo (el contorno negro alrededor del
/// humo gris de una taza). Se queda en los píxeles que son del todo de un color de encima.
///
/// Vale también cuando la capa es un degradado (el de la ventana del cohete, que quedaba debajo de casi todo y
/// asomaba como una línea oscura en cada borde de la llama), y cuando el de encima es un degradado y la capa es
/// plana. Solo entre dos degradados no se retira.
///
/// Y solo si el color propio no está entre los dos de la mezcla: en un degradado cortado en bandas, un píxel
/// sale como mezcla de dos bandas que no son vecinas, y la de en medio no se puede retirar de ahí.
pub fn cobertura_retraida(
    m: &[Mezcla],
    dentro: &[bool],
    propio: usize,
    plano: &[bool],
    pal: &[[u8; 3]],
    ancho: usize,
) -> Vec<f32> {
    let entre = |p: usize, a: usize, b: usize| -> bool {
        if p >= pal.len() || a >= pal.len() || b >= pal.len() {
            return false; // lo transparente no está entre nada
        }
        let f = |c: [u8; 3]| [c[0] as f32, c[1] as f32, c[2] as f32];
        let (p, a, b) = (f(pal[p]), f(pal[a]), f(pal[b]));
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ap = [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let l2 = ab.iter().map(|v| v * v).sum::<f32>().max(1e-6);
        let t = (ap.iter().zip(&ab).map(|(x, y)| x * y).sum::<f32>() / l2).clamp(0.0, 1.0);
        let d2: f32 = (0..3).map(|i| (ap[i] - t * ab[i]).powi(2)).sum();
        d2 < ENTRE * ENTRE
    };
    let cob = cobertura(m, dentro);
    let alto = m.len() / ancho.max(1);
    // Solo en el borde de la capa (algún vecino queda fuera): dentro de ella, retirar abre un agujero que tapa otra
    // forma, y entre los dos bordes suavizados queda un hilo del color de fuera.
    let en_borde = |i: usize| -> bool {
        let (x, y) = (i % ancho, i / ancho);
        x == 0
            || y == 0
            || x + 1 == ancho
            || y + 1 == alto
            || cob[i - 1] < 0.5
            || cob[i + 1] < 0.5
            || cob[i - ancho] < 0.5
            || cob[i + ancho] < 0.5
    };
    m.iter()
        .enumerate()
        .map(|(i, x)| {
            let (a, b) = (x.a as usize, x.b as usize);
            let (da, db) = (dentro[a], dentro[b]);
            let encima = if da { a } else { b };
            if da != db
                && encima != propio
                && propio < pal.len()
                && ((plano[encima] && !entre(propio, a, b)) || (!plano[encima] && plano[propio]))
                && en_borde(i)
            {
                // Borde entre un color de encima y lo de fuera.
                return ((cob[i] - RETRAER) / (1.0 - RETRAER)).clamp(0.0, 1.0);
            }
            cob[i]
        })
        .collect()
}

/// Cobertura de la capa `dentro` en cada píxel.
pub fn cobertura(m: &[Mezcla], dentro: &[bool]) -> Vec<f32> {
    m.iter()
        .map(|x| {
            (if dentro[x.a as usize] { x.t } else { 0.0 })
                + (if dentro[x.b as usize] { 1.0 - x.t } else { 0.0 })
        })
        .collect()
}

type Pt = (f64, f64);
/// Arista de la cuadrícula: (i, j, 0) horizontal de (i,j) a (i+1,j); (i, j, 1) vertical de (i,j) a (i,j+1).
type Arista = (i64, i64, u8);

/// Línea de nivel 0,5 de `v` (ancho×alto, en los centros de los píxeles), con un borde de 0 alrededor
/// para que todo contorno se cierre. Devuelve polígonos cerrados en coordenadas de la imagen.
pub fn contornos(v: &[f32], ancho: usize, alto: usize) -> Vec<Vec<Pt>> {
    contornos_en(v, ancho, alto, None)
}

/// Bloques de `s`×`s` celdas que hay que recorrer (los demás no tienen borde): `activo[by * bw + bx]`.
struct Bloques<'a> {
    activo: &'a [bool],
    bw: usize,
    s: usize,
}

fn contornos_en(v: &[f32], ancho: usize, alto: usize, bloques: Option<Bloques>) -> Vec<Vec<Pt>> {
    let (w, h) = (ancho as i64 + 2, alto as i64 + 2);
    let val = |i: i64, j: i64| -> f32 {
        if i <= 0 || j <= 0 || i >= w - 1 || j >= h - 1 {
            0.0
        } else {
            v[((j - 1) * ancho as i64 + (i - 1)) as usize]
        }
    };
    // Aristas: (i, j, 0) horizontal de (i,j) a (i+1,j); (i, j, 1) vertical de (i,j) a (i,j+1).
    let punto = |e: (i64, i64, u8)| -> Pt {
        let (i, j, d) = e;
        let (a, (i2, j2)) = (val(i, j), if d == 0 { (i + 1, j) } else { (i, j + 1) });
        let b = val(i2, j2);
        let t = if (b - a).abs() < 1e-6 {
            0.5
        } else {
            ((0.5 - a) / (b - a)).clamp(0.0, 1.0)
        } as f64;
        let (x0, y0) = (i as f64 - 0.5, j as f64 - 0.5);
        if d == 0 { (x0 + t, y0) } else { (x0, y0 + t) }
    };
    let mut vecinos: HashMap<Arista, Vec<Arista>, Rapido> = HashMap::default();
    let mut une = |a: (i64, i64, u8), b: (i64, i64, u8)| {
        vecinos.entry(a).or_default().push(b);
        vecinos.entry(b).or_default().push(a);
    };
    let mut celdas: Vec<(i64, i64)> = Vec::new();
    match &bloques {
        None => {
            for j in 0..h - 1 {
                for i in 0..w - 1 {
                    celdas.push((i, j));
                }
            }
        }
        Some(b) => {
            let s = b.s as i64;
            for (k, _) in b.activo.iter().enumerate().filter(|x| *x.1) {
                let (bx, by) = ((k % b.bw) as i64, (k / b.bw) as i64);
                for j in by * s..(by * s + s).min(h - 1) {
                    for i in bx * s..(bx * s + s).min(w - 1) {
                        celdas.push((i, j));
                    }
                }
            }
        }
    }
    for (i, j) in celdas {
        {
            let (v00, v10, v01, v11) = (val(i, j), val(i + 1, j), val(i, j + 1), val(i + 1, j + 1));
            let k = (v00 >= 0.5) as u8
                | ((v10 >= 0.5) as u8) << 1
                | ((v11 >= 0.5) as u8) << 2
                | ((v01 >= 0.5) as u8) << 3;
            let (arriba, derecha, abajo, izquierda) =
                ((i, j, 0), (i + 1, j, 1), (i, j + 1, 0), (i, j, 1));
            match k {
                0 | 15 => {}
                1 | 14 => une(izquierda, arriba),
                2 | 13 => une(arriba, derecha),
                3 | 12 => une(izquierda, derecha),
                4 | 11 => une(derecha, abajo),
                6 | 9 => une(arriba, abajo),
                7 | 8 => une(izquierda, abajo),
                5 | 10 => {
                    let centro = (v00 + v10 + v01 + v11) / 4.0 >= 0.5;
                    if (k == 5) == centro {
                        une(izquierda, abajo);
                        une(arriba, derecha);
                    } else {
                        une(izquierda, arriba);
                        une(derecha, abajo);
                    }
                }
                _ => unreachable!(),
            }
        }
    }
    let mut hechos: std::collections::HashSet<(i64, i64, u8), Rapido> = Default::default();
    let mut claves: Vec<_> = vecinos.keys().copied().collect();
    claves.sort();
    let mut lazos = Vec::new();
    for ini in claves {
        if hechos.contains(&ini) {
            continue;
        }
        let mut lazo = vec![punto(ini)];
        hechos.insert(ini);
        let (mut prev, mut cur) = (ini, vecinos[&ini][0]);
        while cur != ini {
            if !hechos.insert(cur) {
                break;
            }
            lazo.push(punto(cur));
            let n = &vecinos[&cur];
            let sig = if n[0] == prev && n.len() > 1 {
                n[1]
            } else {
                n[0]
            };
            prev = cur;
            cur = sig;
        }
        if lazo.len() >= 3 {
            lazos.push(lazo);
        }
    }
    lazos
}

/// Como `contornos`, pero conservando la tinta de cada píxel: cada uno se parte en `s`×`s` subpíxeles y se
/// llenan tantos como diga su cobertura, empezando por los que la cobertura interpolada (bilineal entre los
/// centros) pone más altos, que son los del lado de los vecinos con más tinta. Con la línea de nivel 0,5 de la
/// cobertura interpolada, un trazo de 1 px que cae entre dos píxeles (los dos al 50 %) no llega a 0,5 en ningún
/// sitio y desaparece; así sale entero, con su anchura. Los puntos, en coordenadas de la imagen.
pub fn contornos_conservando(v: &[f32], ancho: usize, alto: usize, s: usize) -> Vec<Vec<Pt>> {
    if s <= 1 {
        return contornos(v, ancho, alto);
    }
    let (sw, sh) = (ancho * s, alto * s);
    let val = |i: i64, j: i64| -> f32 {
        if i < 0 || j < 0 || i >= ancho as i64 || j >= alto as i64 {
            0.0
        } else {
            v[j as usize * ancho + i as usize]
        }
    };
    // Bilineal sobre los centros de los píxeles (el de (i, j) está en (i + 0,5, j + 0,5)).
    let bilineal = |x: f64, y: f64| -> f32 {
        let (fx, fy) = (x - 0.5, y - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = ((fx - x0) as f32, (fy - y0) as f32);
        let (i, j) = (x0 as i64, y0 as i64);
        let a = val(i, j) * (1.0 - tx) + val(i + 1, j) * tx;
        let b = val(i, j + 1) * (1.0 - tx) + val(i + 1, j + 1) * tx;
        a * (1.0 - ty) + b * ty
    };
    let mut f = vec![0f32; sw * sh];
    let total = s * s;
    let mut sub = vec![0f32; total];
    let mut orden = vec![0f32; total];
    for py in 0..alto {
        for px in 0..ancho {
            let t = v[py * ancho + px].clamp(0.0, 1.0);
            let k = (t * total as f32).round() as usize;
            if k == 0 {
                continue; // todo a 0: debajo de 0,5
            }
            if k >= total {
                for b in 0..s {
                    for a in 0..s {
                        f[(py * s + b) * sw + px * s + a] = 1.0;
                    }
                }
                continue;
            }
            for b in 0..s {
                for a in 0..s {
                    let x = px as f64 + (a as f64 + 0.5) / s as f64;
                    let y = py as f64 + (b as f64 + 0.5) / s as f64;
                    sub[b * s + a] = bilineal(x, y);
                }
            }
            orden.copy_from_slice(&sub);
            orden.sort_by(|p, q| q.total_cmp(p));
            // El umbral, a medio camino entre el último que entra y el primero que no.
            let umbral = (orden[k - 1] + orden[k]) / 2.0;
            for b in 0..s {
                for a in 0..s {
                    // Ya en [0, 1]: los que entran, por encima de 0,5 y con su pendiente; los demás, debajo.
                    let d = sub[b * s + a] - umbral;
                    f[(py * s + b) * sw + px * s + a] = (0.5 + d * 4.0).clamp(0.0, 1.0);
                }
            }
        }
    }
    // Estado de cada píxel: 0 vacío, 1 lleno, 2 a medias. Un bloque de celdas toca los píxeles (bx-1, bx) ×
    // (by-1, by); solo puede tener borde si alguno está a medias o los hay vacíos y llenos.
    let estado = |px: i64, py: i64| -> u8 {
        if px < 0 || py < 0 || px >= ancho as i64 || py >= alto as i64 {
            return 0;
        }
        let i = py as usize * ancho + px as usize;
        let k = (v[i].clamp(0.0, 1.0) * total as f32).round() as usize;
        if k == 0 {
            0
        } else if k >= total {
            1
        } else {
            2
        }
    };
    let (bw, bh) = (ancho + 1, alto + 1);
    let mut activo = vec![false; bw * bh];
    for by in 0..bh as i64 {
        for bx in 0..bw as i64 {
            let e = [
                estado(bx - 1, by - 1),
                estado(bx, by - 1),
                estado(bx - 1, by),
                estado(bx, by),
            ];
            activo[by as usize * bw + bx as usize] =
                e.contains(&2) || (e.contains(&0) && e.contains(&1));
        }
    }
    let k = 1.0 / s as f64;
    contornos_en(
        &f,
        sw,
        sh,
        Some(Bloques {
            activo: &activo,
            bw,
            s,
        }),
    )
    .into_iter()
    .map(|l| {
        let l: Vec<Pt> = l.into_iter().map(|(x, y)| (x * k, y * k)).collect();
        remuestrear(&l, PASO)
    })
    .collect()
}

/// La separación (en píxeles) de los puntos del contorno de subpíxeles al pasarlo al ajuste.
const PASO: f64 = 0.7;

/// Vuelve a muestrear un lazo cerrado con puntos cada `paso` de longitud: el suavizado y el ajuste de curvas
/// están pensados para un punto por píxel, y con los de subpíxel toman el zigzag por esquinas.
fn remuestrear(l: &[Pt], paso: f64) -> Vec<Pt> {
    let n = l.len();
    if n < 4 || paso <= 0.0 {
        return l.to_vec();
    }
    let total: f64 = (0..n).map(|i| dist(l[i], l[(i + 1) % n])).sum();
    let m = ((total / paso).round() as usize).max(4);
    if m >= n {
        return l.to_vec();
    }
    let d = total / m as f64;
    let mut out = Vec::with_capacity(m);
    let (mut i, mut hecho, mut sig) = (0usize, 0.0f64, 0.0f64);
    while out.len() < m {
        let (a, b) = (l[i % n], l[(i + 1) % n]);
        let s = dist(a, b);
        if hecho + s >= sig {
            let t = if s > 0.0 { (sig - hecho) / s } else { 0.0 };
            out.push((a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)));
            sig += d;
        } else {
            hecho += s;
            i += 1;
            if i > 2 * n {
                break;
            }
        }
    }
    out
}

fn dist(a: Pt, b: Pt) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Douglas-Peucker sobre un polígono cerrado.
pub fn simplificar(p: &[Pt], tol: f64) -> Vec<Pt> {
    if p.len() < 4 {
        return p.to_vec();
    }
    fn dp(p: &[Pt], tol: f64, out: &mut Vec<Pt>) {
        let (a, b) = (p[0], p[p.len() - 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = (dx * dx + dy * dy).max(1e-18);
        let (mut im, mut dm) = (0, 0.0);
        for (i, q) in p.iter().enumerate().take(p.len() - 1).skip(1) {
            // La distancia al segmento, no a la recta: en una horquilla (el travesaño de una «e», que va y vuelve
            // por el mismo sitio) la punta cae sobre la recta, se perdía, y el polígono cruzaba la letra.
            let s = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
            let d = ((q.0 - a.0 - s * dx).powi(2) + (q.1 - a.1 - s * dy).powi(2)).sqrt();
            if d > dm {
                dm = d;
                im = i;
            }
        }
        if dm > tol {
            dp(&p[..=im], tol, out);
            out.pop();
            dp(&p[im..], tol, out);
        } else {
            out.push(a);
            out.push(b);
        }
    }
    // Se parte por el punto más lejano del primero, para que el cierre no dependa del arranque.
    let lejos = (1..p.len())
        .max_by(|&i, &j| {
            let d = |k: usize| (p[k].0 - p[0].0).powi(2) + (p[k].1 - p[0].1).powi(2);
            d(i).total_cmp(&d(j))
        })
        .unwrap_or(p.len() / 2);
    let mut a: Vec<Pt> = p[..=lejos].to_vec();
    let mut b: Vec<Pt> = p[lejos..].to_vec();
    b.push(p[0]);
    let mut out = Vec::new();
    dp(&a, tol, &mut out);
    out.pop();
    let mut otra = Vec::new();
    dp(&b, tol, &mut otra);
    out.extend(otra);
    out.pop();
    a.clear();
    out
}

/// Suavizado de Taubin (λ|μ) sobre un lazo cerrado: quita el serrado de la cuadrícula sin encoger la forma.
/// Los puntos donde el contorno gira mucho (esquinas) no se mueven.
pub fn suavizar(p: &[Pt], pasadas: usize) -> Vec<Pt> {
    let n = p.len();
    if n < 8 || pasadas == 0 {
        return p.to_vec();
    }
    // Esquinas: giro de más de 35° entre los vecinos a 2 puntos.
    let fijo: Vec<bool> = (0..n)
        .map(|i| {
            let (a, b, c) = (p[(i + n - 2) % n], p[i], p[(i + 2) % n]);
            let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
            let (lu, lv) = (
                (u.0 * u.0 + u.1 * u.1).sqrt(),
                (v.0 * v.0 + v.1 * v.1).sqrt(),
            );
            if lu < 1e-9 || lv < 1e-9 {
                return true;
            }
            ((u.0 * v.0 + u.1 * v.1) / (lu * lv))
                .clamp(-1.0, 1.0)
                .acos()
                .to_degrees()
                > 35.0
        })
        .collect();
    let mut q = p.to_vec();
    for _ in 0..pasadas {
        for k in [0.5, -0.53] {
            let r = q.clone();
            for i in 0..n {
                if fijo[i] {
                    continue;
                }
                let (a, c) = (r[(i + n - 1) % n], r[(i + 1) % n]);
                q[i] = (
                    r[i].0 + k * ((a.0 + c.0) / 2.0 - r[i].0),
                    r[i].1 + k * ((a.1 + c.1) / 2.0 - r[i].1),
                );
            }
        }
    }
    q
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_borde_de_un_trazo_fino_es_mezcla_con_su_color() {
        // Un trazo negro de un píxel sobre blanco, con su borde gris arriba y abajo. La paleta tiene el negro (de
        // otra parte del dibujo) y un naranja; el gris se explicaba con el blanco y el naranja, que es el color
        // más parecido, y no con el negro del centro del trazo, que no es plano.
        let (w, h) = (9u32, 5u32);
        let mut px = Vec::new();
        for y in 0..h {
            for _ in 0..w {
                let v = match y {
                    2 => 0,
                    1 | 3 => 128,
                    _ => 255,
                };
                px.extend([v, v, v, 255]);
            }
        }
        let im = Rgba::nueva(w, h, px);
        let pal = [[255, 255, 255], [0, 0, 0], [200, 120, 60]];
        let mut m = vec![Mezcla { a: 0, b: 0, t: 1.0 }; (w * h) as usize];
        for x in 0..w as usize {
            m[2 * w as usize + x] = Mezcla { a: 1, b: 1, t: 1.0 };
            for y in [1, 3] {
                m[y * w as usize + x] = Mezcla { a: 2, b: 0, t: 0.6 };
            }
        }
        let cambiados = afinar(&im, &pal, &mut m, 2, &[None, None, None]);
        assert_eq!(cambiados, 2 * w as usize);
        let g = m[w as usize + 4];
        assert!(
            (g.a, g.b) == (1, 0) || (g.a, g.b) == (0, 1),
            "el gris, de blanco y negro: {}-{}",
            g.a,
            g.b
        );
        // Con el color de un degradado, el píxel no se toca.
        let mut m2 = m.clone();
        m2[w as usize + 4] = Mezcla { a: 2, b: 0, t: 0.6 };
        let degradado = Some(crate::modelo::Relleno::Color([200, 120, 60]));
        afinar(&im, &pal, &mut m2, 2, &[None, None, degradado]);
        assert_eq!(m2[w as usize + 4].a, 2);
    }
}
