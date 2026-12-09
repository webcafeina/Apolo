//! Paleta automática: cuántos colores tiene de verdad una imagen plana, sin contar los del suavizado.
//!
//! Hipótesis (variante «a» del plan): en un logotipo o una ilustración, los colores de verdad son los
//! de los píxeles «planos», rodeados de píxeles iguales; los de los bordes son mezclas del suavizado y
//! no cuentan. Se agrupan los colores planos por cercanía y cada píxel se lleva al más cercano.

use crate::imagen::Rgba;
use std::collections::HashMap;

fn dist2(a: [u8; 3], b: [u8; 3]) -> u32 {
    let d = |i: usize| (a[i] as i32 - b[i] as i32).pow(2) as u32;
    d(0) + d(1) + d(2)
}

/// Dos colores planos a menos de esto (distancia RGB) son el mismo, salvo que el segundo sea «fuerte»…
const RADIO_GRUPO: u32 = 28;
/// …que tenga píxeles para ser un color por sí mismo y esté a más de esto de todos los anteriores: los brillos de
/// la pizza o las bandas de un degradado cortado son colores de verdad a 15 o 20 de su vecino, y unidos al de al
/// lado se perdían (noto-1f355 pasó de 52 a 78 de nota).
const RADIO_FUERTE: u32 = 14;

/// Los colores planos agrupados, de más a menos frecuentes. Vacío si no hay casi nada plano (fotos).
pub fn detectar(im: &Rgba, maximo: usize) -> Vec<[u8; 3]> {
    let (w, h) = (im.ancho as i64, im.alto as i64);
    let mut cuenta: HashMap<[u8; 3], u32> = HashMap::new();
    let mut planos = 0u32;
    let mut opacos = 0u32;
    for y in 0..h {
        for x in 0..w {
            // Lo que no es opaco no cuenta: su color, aplanado sobre blanco, no es suyo.
            if im.alfa((y * w + x) as usize) < 255 {
                continue;
            }
            opacos += 1;
            let c = im.color(x as u32, y as u32);
            let mut plano = true;
            'v: for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let n = im.color(nx as u32, ny as u32);
                    if im.alfa((ny * w + nx) as usize) < 255
                        || (0..3).any(|i| (n[i] as i32 - c[i] as i32).abs() > 10)
                    {
                        plano = false;
                        break 'v;
                    }
                }
            }
            if plano {
                *cuenta.entry(c).or_default() += 1;
                planos += 1;
            }
        }
    }
    if planos < opacos / 5 {
        return Vec::new();
    }
    let mut colores: Vec<([u8; 3], u32)> = cuenta.into_iter().collect();
    colores.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let minimo = (planos / 2000).max(6);
    let mut grupos: Vec<([u8; 3], u32)> = Vec::new();
    for (c, n) in colores {
        let cerca = grupos
            .iter()
            .position(|g| dist2(g.0, c) <= RADIO_GRUPO * RADIO_GRUPO);
        let fuerte = n >= minimo
            && grupos
                .iter()
                .all(|g| dist2(g.0, c) > RADIO_FUERTE * RADIO_FUERTE);
        match cerca {
            Some(i) if !fuerte => grupos[i].1 += n,
            _ => grupos.push((c, n)),
        }
    }
    grupos.retain(|g| g.1 >= minimo);
    grupos.truncate(maximo);
    grupos.into_iter().map(|g| g.0).collect()
}

/// Lleva cada píxel al color más cercano de la paleta.
pub fn aplicar(im: &Rgba, paleta: &[[u8; 3]]) -> Rgba {
    let mut px = im.px.clone();
    let mut cache: HashMap<[u8; 3], [u8; 3]> = HashMap::new();
    for p in px.as_chunks_mut::<4>().0 {
        let c = [p[0], p[1], p[2]];
        let r = *cache.entry(c).or_insert_with(|| {
            *paleta
                .iter()
                .min_by_key(|q| dist2(**q, c))
                .expect("paleta vacía")
        });
        p[..3].copy_from_slice(&r);
    }
    Rgba {
        ancho: im.ancho,
        alto: im.alto,
        px,
        alfa: im.alfa.clone(),
    }
}

/// Cuantiza con libimagequant (la de Apolo) a `n` colores, sin tramado. Para fotos.
pub fn cuantizar(im: &Rgba, n: u32) -> Result<(Rgba, Vec<[u8; 3]>), String> {
    let mut liq = imagequant::new();
    liq.set_max_colors(n).map_err(|e| e.to_string())?;
    let px: Vec<imagequant::RGBA> = im
        .px
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .map(|(i, p)| imagequant::RGBA::new(p[0], p[1], p[2], im.alfa(i)))
        .collect();
    let mut img = liq
        .new_image(px, im.ancho as usize, im.alto as usize, 0.0)
        .map_err(|e| e.to_string())?;
    let mut res = liq.quantize(&mut img).map_err(|e| e.to_string())?;
    res.set_dithering_level(0.0).map_err(|e| e.to_string())?;
    let (pal, idx) = res.remapped(&mut img).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(im.px.len());
    for i in idx {
        let c = pal[i as usize];
        out.extend_from_slice(&[c.r, c.g, c.b, 255]);
    }
    Ok((
        Rgba {
            ancho: im.ancho,
            alto: im.alto,
            px: out,
            alfa: im.alfa.clone(),
        },
        // Los colores transparentes de la paleta, fuera: lo transparente va aparte.
        pal.iter()
            .filter(|c| c.a >= 128)
            .map(|c| [c.r, c.g, c.b])
            .collect(),
    ))
}

/// Todos los colores distintos (pixel art).
pub fn exactos(im: &Rgba) -> Vec<[u8; 3]> {
    let mut cuenta: HashMap<[u8; 3], u32> = HashMap::new();
    for (i, p) in im.px.as_chunks::<4>().0.iter().enumerate() {
        if im.alfa(i) >= 128 {
            *cuenta.entry([p[0], p[1], p[2]]).or_default() += 1;
        }
    }
    let mut v: Vec<_> = cuenta.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.into_iter().map(|x| x.0).collect()
}

/// ¿Sin suavizado? Casi ningún píxel (menos del 0,3 %) tiene un color intermedio, lejos de todos los de
/// su paleta. Contar colores no sirve: un dibujo en blanco y negro suavizado tiene pocos grises distintos.
pub fn sin_suavizado(im: &Rgba) -> bool {
    let p = detectar(im, 64);
    if p.is_empty() {
        return false;
    }
    // Solo los opacos: el borde de una figura sobre transparente tiene alfa intermedio, no color.
    let (mut opacos, mut intermedios) = (0usize, 0usize);
    for (i, q) in im.px.as_chunks::<4>().0.iter().enumerate() {
        if im.alfa(i) < 255 {
            continue;
        }
        opacos += 1;
        let c = [q[0], q[1], q[2]];
        if p.iter().all(|k| dist2(*k, c) > 20 * 20) {
            intermedios += 1;
        }
    }
    (intermedios as f64) < 0.003 * opacos.max(1) as f64
}

/// La parte de los píxeles con textura: los que se apartan de su vecino de la derecha o de abajo más de lo que
/// cambia un degradado (6 en algún canal) y menos que un borde (40). En una foto hay textura en casi todas partes
/// (grano, piel, hojas); en un dibujo, aunque tenga degradados, casi todo es liso o borde. Se mira la misma
/// muestra que `colores_por_pixel`, y solo donde los tres píxeles son opacos.
pub fn textura(im: &Rgba) -> f64 {
    let (w, h) = (im.ancho as usize, im.alto as usize);
    if w < 2 || h < 2 {
        return 0.0;
    }
    let paso = ((w * h) as f64 / MUESTRA_COLORES as f64)
        .sqrt()
        .ceil()
        .max(1.0) as usize;
    let (mut con, mut total) = (0usize, 0usize);
    for y in (0..h - 1).step_by(paso) {
        for x in (0..w - 1).step_by(paso) {
            let i = y * w + x;
            if im.alfa(i) < 255 || im.alfa(i + 1) < 255 || im.alfa(i + w) < 255 {
                continue;
            }
            let c = |j: usize| &im.px[j * 4..j * 4 + 3];
            let (a, b, d) = (c(i), c(i + 1), c(i + w));
            let m = (0..3)
                .map(|k| a[k].abs_diff(b[k]).max(a[k].abs_diff(d[k])))
                .max()
                .unwrap_or(0);
            total += 1;
            if (7..=40).contains(&m) {
                con += 1;
            }
        }
    }
    con as f64 / total.max(1) as f64
}

/// Cuántos píxeles mira `colores_por_pixel`, como mucho.
const MUESTRA_COLORES: usize = 65_536;

/// Colores distintos por píxel: en una foto, cada píxel casi tiene el suyo. Se mira una muestra repartida por
/// la imagen de unos 65.000 píxeles, para que no dependa del tamaño: en una foto grande los colores se repiten
/// más, y los arándanos del banco a 1.280 px daban 0,047 y pasaban por dibujo (75 s y 10 MB).
pub fn colores_por_pixel(im: &Rgba) -> f64 {
    let (w, h) = (im.ancho as usize, im.alto as usize);
    let paso = ((w * h) as f64 / MUESTRA_COLORES as f64)
        .sqrt()
        .ceil()
        .max(1.0) as usize;
    let mut distintos = std::collections::HashSet::new();
    let mut opacos = 0usize;
    for y in (0..h).step_by(paso) {
        for x in (0..w).step_by(paso) {
            let i = y * w + x;
            if im.alfa(i) == 255 {
                let q = &im.px[i * 4..i * 4 + 3];
                distintos.insert([q[0], q[1], q[2]]);
                opacos += 1;
            }
        }
    }
    distintos.len() as f64 / opacos.max(1) as f64
}

/// Error (distancia RGB al cuadrado) de la mejor mezcla de dos colores de `cand` (o de uno solo) para `c`.
fn error_mezcla(pal: &[[f32; 3]], cand: &[usize], c: [f32; 3]) -> f32 {
    let d2 = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
    let mut err = f32::MAX;
    for (ia, &a) in cand.iter().enumerate() {
        err = err.min(d2(pal[a], c));
        for &b in &cand[ia + 1..] {
            let (pa, pb) = (pal[a], pal[b]);
            let d = [pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]];
            let n = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            if n < 1.0 {
                continue;
            }
            let t = (((c[0] - pb[0]) * d[0] + (c[1] - pb[1]) * d[1] + (c[2] - pb[2]) * d[2]) / n)
                .clamp(0.0, 1.0);
            err = err.min(d2(
                [pb[0] + t * d[0], pb[1] + t * d[1], pb[2] + t * d[2]],
                c,
            ));
        }
    }
    err
}

/// Más mal explicado que esto (distancia RGB) por la paleta, un píxel puede ser de un trazo fino.
const SIN_EXPLICAR: f32 = 20.0;

/// Los colores de los trazos finos (texto pequeño, filetes de 1 o 2 px) que `detectar` no ve porque ningún
/// píxel suyo es plano: todo el trazo es borde suavizado, mezcla de su color y el del fondo. Se toman los
/// píxeles que ninguna mezcla de la paleta explica, se queda cada uno con el color puro del fondo que tiene
/// cerca, y de ellos solo los del centro del trazo (los que más se apartan de ese fondo entre sus vecinos). Se
/// agrupan por color, y de cada grupo con bastantes píxeles sale un color nuevo: la media de su cuarta parte
/// más alejada del fondo, que es la más cerca del color de verdad.
pub fn trazos_finos(im: &Rgba, paleta: &[[u8; 3]]) -> Vec<[u8; 3]> {
    let (w, h) = (im.ancho as i64, im.alto as i64);
    if paleta.is_empty() || w < 3 || h < 3 {
        return Vec::new();
    }
    let pal: Vec<[f32; 3]> = paleta
        .iter()
        .map(|c| [c[0] as f32, c[1] as f32, c[2] as f32])
        .collect();
    let d2 = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
    let col = |x: i64, y: i64| {
        let c = im.color(x as u32, y as u32);
        [c[0] as f32, c[1] as f32, c[2] as f32]
    };
    let cercano = |c: [f32; 3]| {
        (0..pal.len())
            .min_by(|&i, &j| d2(pal[i], c).total_cmp(&d2(pal[j], c)))
            .unwrap_or(0)
    };
    let n = (w * h) as usize;
    // El color de la paleta del que cada píxel es muestra pura (a menos de 12), si lo es.
    let puro: Vec<Option<usize>> = (0..n)
        .map(|i| {
            let (x, y) = (i as i64 % w, i as i64 / w);
            if im.alfa(i) < 255 {
                return None;
            }
            let c = col(x, y);
            let k = cercano(c);
            (d2(pal[k], c) <= 144.0).then_some(k)
        })
        .collect();
    // Por píxel sin explicar: su fondo (el color puro más repetido cerca) y lo que se aparta de él.
    let mut fondo: Vec<Option<usize>> = vec![None; n];
    let mut lejos = vec![0f32; n];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if im.alfa(i) < 255 || puro[i].is_some() {
                continue;
            }
            let mut cuenta: Vec<(usize, u32)> = Vec::new();
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    if let Some(k) = puro[(ny * w + nx) as usize] {
                        match cuenta.iter_mut().find(|e| e.0 == k) {
                            Some(e) => e.1 += 1,
                            None => cuenta.push((k, 1)),
                        }
                    }
                }
            }
            let c = col(x, y);
            let mut cand: Vec<usize> = cuenta.iter().map(|e| e.0).collect();
            let propio = cercano(c);
            if !cand.contains(&propio) {
                cand.push(propio);
            }
            if error_mezcla(&pal, &cand, c) <= SIN_EXPLICAR * SIN_EXPLICAR {
                continue;
            }
            let Some(&(k, _)) = cuenta.iter().max_by_key(|e| (e.1, std::cmp::Reverse(e.0))) else {
                continue;
            };
            fondo[i] = Some(k);
            lejos[i] = d2(pal[k], c).sqrt();
        }
    }
    // Los del centro del trazo: ningún vecino con el mismo fondo se aparta más.
    let mut picos: Vec<([f32; 3], f32)> = Vec::new();
    let mut sin_explicar = 0usize;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let Some(k) = fondo[i] else { continue };
            sin_explicar += 1;
            let mut cima = true;
            'v: for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if (dx, dy) == (0, 0) || nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let j = (ny * w + nx) as usize;
                    if fondo[j] == Some(k) && lejos[j] > lejos[i] {
                        cima = false;
                        break 'v;
                    }
                }
            }
            // Y fino de verdad: su fondo a uno y otro lado, a 2 píxeles como mucho, en horizontal, vertical o
            // diagonal. Dentro de una letra con degradado tampoco hay nada que la paleta explique, pero no hay
            // fondo a los dos lados, y sus colores romperían el degradado.
            let es_fondo = |nx: i64, ny: i64| {
                nx >= 0 && ny >= 0 && nx < w && ny < h && puro[(ny * w + nx) as usize] == Some(k)
            };
            let flanco = |dx: i64, dy: i64| (1..=2).any(|s| es_fondo(x + s * dx, y + s * dy));
            let fino = [(1, 0), (0, 1), (1, 1), (1, -1)]
                .iter()
                .any(|&(dx, dy)| flanco(dx, dy) && flanco(-dx, -dy));
            if cima && fino {
                picos.push((col(x, y), lejos[i]));
            }
        }
    }
    let opacos = (0..n).filter(|&i| im.alfa(i) == 255).count();
    if sin_explicar < 20 {
        return Vec::new();
    }
    // Agrupados por color, empezando por los más alejados del fondo.
    picos.sort_by(|a, b| b.1.total_cmp(&a.1));
    // Cada grupo: su primer color y sus picos (color y distancia al fondo).
    type Pico = ([f32; 3], f32);
    let mut grupos: Vec<([f32; 3], Vec<Pico>)> = Vec::new();
    for p in picos {
        match grupos.iter_mut().find(|g| d2(g.0, p.0) <= 24.0 * 24.0) {
            Some(g) => g.1.push(p),
            None => grupos.push((p.0, vec![p])),
        }
    }
    let minimo = (opacos / 4000).max(12);
    let mut nuevos: Vec<[u8; 3]> = Vec::new();
    for (_, mut v) in grupos {
        if v.len() < minimo {
            continue;
        }
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        let cuarto = &v[..v.len().div_ceil(4)];
        let m = cuarto.iter().fold([0f32; 3], |s, p| {
            [s[0] + p.0[0], s[1] + p.0[1], s[2] + p.0[2]]
        });
        let k = cuarto.len() as f32;
        let c = [m[0] / k, m[1] / k, m[2] / k];
        // Si la paleta (con lo ya añadido) lo explica, no es un color nuevo.
        let mut todos = pal.clone();
        todos.extend(
            nuevos
                .iter()
                .map(|c| [c[0] as f32, c[1] as f32, c[2] as f32]),
        );
        let cand: Vec<usize> = (0..todos.len()).collect();
        if error_mezcla(&todos, &cand, c) <= SIN_EXPLICAR * SIN_EXPLICAR {
            continue;
        }
        nuevos.push([c[0].round() as u8, c[1].round() as u8, c[2].round() as u8]);
    }
    nuevos
}
