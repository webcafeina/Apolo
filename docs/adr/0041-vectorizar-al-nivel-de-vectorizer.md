# ADR 0041 — Vectorizar al nivel de Vectorizer.ai: texto fino, bandas y bordes

**Fecha:** 2026-12-09 · **Estado:** hecha en el motor (`crates/vector`); sin publicar, va en la próxima versión

## Contexto

El cliente pidió llevar vectorizar «al nivel de excelencia de Vectorizer.ai, no solo mejorar el logo para Aldea»
(2026-12-09). Para medirlo en general se añadieron seis logos con texto al banco (`texto-*`, CC0) y el cliente pasó
por Vectorizer.ai 30 imágenes más: hay referencia para **47 dibujos** (logotipos, ilustraciones y blanco y negro),
más Aldea (solo local; es del cliente).

Con el motor de la 1.1.3, la media de esos 47 era **75,2 frente a 80,8** de Vectorizer.ai, con 28 casos a más de un
punto por debajo. Lo que fallaba, mirado imagen a imagen:

- **El texto pequeño desaparecía**: su color no entraba en la paleta (que solo toma píxeles planos, y un trazo de
  1-2 px no tiene ninguno), y un trazo de menos de un píxel no llega nunca a 0,5 de cobertura.
- **Los brillos y las bandas se perdían**: dos colores planos a menos de 28 se unían, y los brillos de la pizza o las
  bandas de un degradado cortado están a 15 o 20 de su vecino.
- **Un filo de la capa de abajo asomaba** alrededor de las de encima (el contorno negro alrededor del humo gris de una
  taza): las dos capas acaban en el mismo borde y su ajuste de curvas no coincide.
- **Un gris de una línea fina salía rojo**: el segundo color de la mezcla era el más cercano de la paleta, no el que
  la explica.

## Decisión

Ocho cambios en `crates/vector`, cada uno medido en el banco entero:

1. **Colores de los trazos finos** (`paleta::trazos_finos`): píxeles que ninguna mezcla de los colores de alrededor
   explica (error de más de 20), que son el pico de su zona y **finos** (el fondo a uno o dos píxeles por los dos
   lados), agrupados; un grupo con bastantes picos aporta la media de su cuarto más lejano del fondo. Sin el
   requisito de finos tomaba los píxeles de los degradados.
2. **Colores «fuertes»** (`paleta::detectar`): un color con píxeles para ser uno por sí mismo y a más de 14 de todos
   los anteriores no se une al de al lado aunque esté a menos de 28.
3. **Contorno conservando la tinta** (`subpixel::contornos_conservando`): cada píxel se parte en 4 × 4 y se llenan
   tantos subpíxeles como diga su cobertura, empezando por los del lado con más tinta. Un trazo de 1 px que cae entre
   dos píxeles sale entero. Solo se recorren los bloques con borde, y el contorno se vuelve a muestrear cada 0,7 px:
   el suavizado y el ajuste están pensados para un punto por píxel, y con los de subpíxel tomaban el zigzag por
   esquinas.
4. **Retirar la capa de debajo** (`subpixel::cobertura_retraida`) en el borde entre un color de encima y lo de fuera,
   hasta donde la de encima cubre el 90 % del píxel. Solo entre colores planos (no degradados), solo si el color de la
   capa no está entre los dos de la mezcla (en un degradado en bandas, la de en medio no se retira) y **solo en el
   borde de la capa**: dentro abría un agujero, otra forma lo tapaba, y entre los dos bordes suavizados quedaba un hilo
   blanco.
5. **La mezcla con el color que la explica** (`subpixel::afinar`): para un píxel mal explicado, también el color de
   la paleta que mejor lo explica mezclado con alguno de los suyos, **solo si lo explica casi exacto** (error de 10 o
   menos): en el borde de un degradado aproximado, cualquier color lejano «explica» un poco mejor.
6. **Comprobar el área** de cada forma ajustada (`geometria::area_forma`): si se aparta de la del contorno más de la
   mitad (o de 6 px²), el polígono simplificado. Un hilo que se cierra sobre sí mismo salía del ajuste como un
   triángulo de quince píxeles.
7. **Vecinas por contacto** (`degradado::fusionar`): un color sin borde de mezcla con nadie cuenta como vecino del que
   toca píxel a píxel. Con el punto 2, un fondo en degradado suave se parte en tres bandas sin píxeles de mezcla entre
   ellas, y no se unían en un degradado.
8. **Lo mismo que el punto 5, ya en la primera pasada** (`subpixel::mezclas`), con los colores que tienen algún píxel
   puro a 8 px o menos, y no para los píxeles que salen como fondo puro. En una tarjeta con texto gris pequeño
   (`texto-tarjeta`), dentro de las letras no hay fondo blanco a dos píxeles, el gris salía como azul marino puro (a
   70), y el azul marino del nombre y el gris de las señas acababan en un degradado falso; `afinar` no lo arreglaba
   porque no toca los colores de un degradado. De 20,7 a 62,1. Con los píxeles de fondo puro (los restos claros
   alrededor de una figura) cambiaba el orden de las capas: la cara sonriente bajaba de 74,6 a 67 con un halo en el
   brillo de los ojos, y así se queda en 67,2 (Vectorizer.ai, 49,2), casi igual a la vista.

## Alternativas descartadas

- **Radio de 14 para todos los colores** (en vez de los fuertes): 79,9; partía colores con pocos píxeles y Aldea bajaba
  de 47 a 29.
- **Repartir la tinta solo donde el contorno de siempre la pierde** («híbrido»): 77,2 frente a 78,7. La tinta
  repartida también coloca mejor los bordes normales.
- **Retirar la capa del todo** (cobertura 0 en el borde): la mejor nota (82,4), pero con escalones de subpíxel que el
  ajuste copia nodo a nodo: la bandera de Sudáfrica pasaba de 241 a 3.923 nodos.
- **Retirar solo una parte** (cobertura × 0,3 o 0,5): de 0,5 a 1,2 puntos menos.
- **Retirar solo si asomar se nota más que un hueco** (por distancias de color): la bandera de Corea perdía 9 puntos.
- **Douglas-Peucker y luego meter puntos**, en vez de volver a muestrear: de 2,5 a 5 puntos menos en casi todo.
- **El candidato global en la primera pasada de mezclas**, sin exigir que explique casi exacto: la cara sonriente
  bajaba de 75 a 4. Con la exigencia (punto 8) sí; probado también solo para píxeles explicados con un color puro
  (peor: el Apolo plano −5,8) y sin límite de distancia (peor: Sudáfrica −3,4).
- **Contar siempre el contacto entre colores planos** como borde compartido: el león −8,6, la cara sonriente −15.

## Consecuencias

- **Peso**: los 49 dibujos pesan 1,05 MB (Vectorizer.ai, 1,11; antes, 0,57); sin las dos tarjetas, un 10 % más que
  Vectorizer.ai. Bajar el detalle hasta su peso quitaba la ventaja: la nota cuesta bytes.
- **Tiempo**: ilustraciones de 0,3 a 0,6 s de media (1,0 como mucho), logotipos de 0,5 a 0,6 s (1,7 como mucho),
  fotos de 2,3 a unos 7 s (8,6 como mucho). Dentro de los objetivos del hito 2 (2 s y 10 s).
- **Fotos**: de 10,8 a 19,1 de nota media, y de 19,7 a 28,0 MB.
- Quedan **8 casos a más de un punto** de Vectorizer.ai: la tarjeta (−15,6), el cohete de noto (−8,7), marea (−8,2;
  y 2,2 por debajo de la 1.1.3), la librería (−7,5), el arcoíris (−5,8), la bici (−2,6), Canadá a 128 px y el girasol
  (−1,3).

## Verificación

- **Banco completo** (`laboratorio/vectorizar`, 62 casos, 2026-12-09), los 49 dibujos con referencia (con marea y
  tarjeta, que llegaron después; con los siete primeros cambios y 47 dibujos eran 84,70 frente a 80,77):

  | | Media | A más de 1 punto de Vectorizer.ai | Peso |
  |---|---|---|---|
  | Vectorizer.ai | 80,65 | — | 1,11 MB |
  | Motor de la 1.1.3 | 73,86 | 30 | 0,57 MB |
  | **Ahora** | **84,05** | **8** | 1,05 MB |

  Pixel art, 100 (igual). Blanco y negro, de 83,2 a 86,1. Texto: café de 8,5 a 83,3 (Vectorizer.ai 65,9), hoja de
  41,7 a 79,3 (75,6), aurora de 60,6 a 77,6 (64,4), librería de 2,1 a 71,8 (79,3), tarjeta de 12,1 a 62,1 (77,6),
  marea de 72,1 a 69,9 (78,1). **Aldea, de 47,2 a 61,8** (Vectorizer.ai 55,5).
- **Con los valores por defecto da exactamente lo mismo** que la mejor variante medida con variables de entorno
  (cero diferencias en nota y bytes en los 62 casos), y quitar las variables de los bucles no cambió nada más que el
  tiempo.
- Las pruebas de `apolo-vector` en verde, incluida la del fondo en degradado partido (que el punto 7 arregla).
- **Visto por el cliente** (galería privada «Apolo frente a Vectorizer.ai», 46 dibujos, con los siete primeros
  cambios): «en general lo veo bastante bien».
- **No comprobado, o peor de lo que dice la nota**: en Aldea, las letras grandes con degradado salen mejor que en
  Vectorizer.ai (que las pasa a bandas), pero **el texto pequeño sale con el borde áspero** y el suyo, limpio: la nota
  gana y el ojo no. Y la nota es SSIMULACRA 2, que castiga mucho los artefactos
  pequeños (73 píxeles costaban 9 puntos en la cara sonriente): hay que mirar las imágenes, no solo la media.
