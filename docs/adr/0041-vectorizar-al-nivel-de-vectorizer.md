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

Once cambios en `crates/vector`, cada uno medido en el banco entero:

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
9. **El par de los dos colores puros pegados al píxel** (a 1 px), si lo explica casi exacto y el píxel estaba mal
   explicado. En el borde de una letra pequeña sin ningún píxel plano cerca, el único candidato era el color más
   parecido: en `texto-marea`, el turquesa del degradado de las letras grandes, a 110 de un gris del subtítulo, y salían
   puntos turquesa dentro de las letras. Marea, de 69,9 a 76,2.
10. **Una forma pequeña ajustada se compara con su contorno** (`motor::pintar`, menos de 3.000 px²): si algún punto se
    aleja más de 2 px o si se corta a sí misma cuando el contorno no, se usa el polígono, y ese polígono con la mitad
    de tolerancia que antes. La R de un texto de 10 px salía con la panza rellena y un pico: el ajuste unía bien los
    vértices pero en otro orden, y como cada vértice caía sobre el contorno y el área se compensaba a medias (30,7 frente
    a 52,1), ni la comprobación del área del punto 6 ni la distancia lo veían. Librería, de 71,8 a 80,5; marea, a 83,3;
    Canadá a 128 px, de 89,9 a 93,5. Las fotos no pasan por aquí: no se nota y tienen miles de formas pequeñas.
11. **Un píxel muy mal explicado (a más de 90) busca su par entre toda la paleta**, no solo entre sus candidatos. En la
    tarjeta (blanco, naranja y azul marino), el gris de las señas, de 1 px, nunca llega a su tinta: queda en
    (105, 112, 124), que es azul marino al 37 % sobre blanco, pero salía como naranja puro (a 150, y el azul marino a
    152) porque no había azul marino puro cerca. Esos 342 falsos naranjas hacían del naranja un degradado de naranja a
    gris, y el subtítulo naranja salía gris y sin tilde. De 68,4 a 80,6 (Vectorizer.ai, 77,6). A 60 rompía el borde
    de las letras con degradado de marea (−20).
12. **Dos fallos de geometría que dejaban pasar un pico** en una letra pequeña. La simplificación del polígono
    (`subpixel::simplificar`, Douglas-Peucker) medía la distancia a la recta y no al segmento: en una horquilla, como
    el travesaño de una «e» de 10 px, que va y vuelve por el mismo sitio, la punta cae sobre la recta y se perdía, y
    el polígono cruzaba el ojo de la letra. Y `geometria::puntos_forma`, que usa la comprobación del punto 10, tomaba
    de cada recta solo su arranque: una recta larga con los dos extremos sobre el contorno no se apartaba de él en
    ningún punto que se mirase. Ahora cada recta va en cuatro trozos. En el banco, igual (85,02; Aldea, de 61,5 a
    62,3), pero con otras mezclas la «e» de marea salía rota y la nota caía de 83,6 a 63.
13. **Un radial que no vale deja paso al lineal** (`degradado::ajustar`). En un degradado recto, el ajuste radial pone
    el centro casi en el infinito y empata con el lineal; si ganaba por una milésima, se descartaba por radio absurdo
    y con él el degradado entero, sin probar el lineal: la mitad de arriba de la «M» de marea salía plana. Marea, de
    83,6 a 84,1; nada más cambia.
14. **El borde de una letra pequeña junto al fondo** (`subpixel::mezclas`): si el píxel queda explicado a más de 12,
    hay fondo puro a 3 px o menos y el fondo con su mejor pareja de toda la paleta lo explica casi exacto (a 10 o
    menos) y diez veces mejor en error cuadrático, se queda esa pareja. Solo con un fondo que tiene la mitad de los
    píxeles planos o más. En Aldea, un gris (40, 41, 42) del centro de una letra salía como el verde oscuro de la «a»
    grande, a 17, porque no había fondo plano a 2 px para hacer la pareja buena (blanco y tinta, a 1): cada letra
    quedaba repartida entre dos colores, con huecos. Ahora sale maciza y de un color, como en el original y en
    Vectorizer.ai. Aldea, de 62,3 a 73,0; marea a 84,6; la tarjeta a 81,2. **Baja la nota de cuatro sin defecto que
    se vea**, salvo un punto rojo oscuro en el remate de una «a» de librería: librería 77,6 (−2,9), el café de
    OpenMoji 85,4 (−2,0), la pizza 87,9 (−1,2) y el café tostado 83,6 (−1,4). En el café de OpenMoji solo cambian 4
    píxeles de la mezcla, pero el ajuste de la curva negra se mueve en todo el contorno. **Lo aceptó el cliente** tras
    verlo en la galería (sección «Por decidir»): «es aceptable, mételo ya».
15. **Retirar también con degradados** (`subpixel::cobertura_retraida`, el punto 4): la capa de debajo se retira en
    el borde de la de encima con lo de fuera aunque la capa sea un degradado, y aunque lo sea la de encima si la capa
    es plana; solo entre dos degradados no. En el cohete, el degradado de la ventana quedaba debajo de casi todo y su
    gris oscuro asomaba como una línea en cada borde de la llama, y el rojo oscuro y el gris, en el borde de fuera.
    Se excluyeron en su día porque retirar bajo un degradado abría huecos en Aldea y en el icono de Apolo; hoy no:
    Aldea sube a 74,2 y el icono baja 0,8 (69,2; Vectorizer.ai 29,8), sin hueco a la vista. Mirar si la capa tiene
    píxeles propios cerca antes de retirar daba exactamente lo mismo, y no se puso. **El cohete, de 68,1 a 77,1**
    (Vectorizer.ai 76,7); la sonrisa de noto, de 67,2 a 69,5.
16. **La recta larga manda en la junta con una curva** (`poli::afilar`, `RECTA_FIABLE` 20 px y `PEGAR_A_RECTA`
    0,5 px): hasta ahora, en la junta de una recta con una curva mandaba siempre el extremo de la curva y la recta
    se torcía hacia él. Una recta larga está ajustada a cientos de puntos y es más fiable: el extremo de la curva se
    lleva a ella si está a menos de medio píxel. En el arcoíris, la recta de abajo de la capa roja (260 px, que pasa
    por debajo de todas las bandas) bajaba un cuarto de píxel hacia la esquina y pintaba una franja rosa bajo el
    amarillo y el verde. **El arcoíris, de 82,1 a 87,3** (Vectorizer.ai 87,9); **la bici, de 84,5 a 87,1**, y el café
    de OpenMoji, de 85,4 a 87,6: los dos pasan por encima. Con cualquier recta (sin el mínimo de 20 px) daba lo
    mismo en la media pero torcía rectas cortas mal ajustadas (la puerta de la casa de Tabler, la luna de Turquía,
    −1,6 y −1,9). Descartados: volver a ajustar las curvas con la tolerancia del polígono cuando no ahorran nodos
    (el borde de fuera del arcoíris sale en rectas de 15 a 20 px, pero con curvas la nota baja en todos: 84,70),
    poner horizontales y verticales las rectas casi alineadas (mezclado en las banderas) y reajustar la recta
    quitando los puntos que más se apartan (nada). Lo peor que deja: la pluma, −0,7, sin nada que se vea.
17. **Fuera las piezas de una capa sin ningún píxel de su color** (`motor::sin_piezas_ajenas`, `PROPIO_MINIMO`
    0,25): la cobertura de una capa incluye las de encima, así que cada forma de encima dejaba su copia debajo, en
    cada capa inferior, aunque no la tocara (los rayos del sol de Apolo, enteros bajo el amarillo del disco y bajo el
    crema de las hojas). No se veía, pero con la retirada del borde (puntos 4 y 15) su contorno salía en escalones de
    píxel, nodo a nodo: **el sol de la web pasaba de 7 KB a 29 KB** al medirlo para la 1.1.4, más que su PNG (20 KB).
    Ahora se quitan las piezas (8-conexas, con cualquier cobertura) en las que el color de la capa no pone al menos un
    cuarto de ningún píxel. **Los 49 dibujos, de 1,00 a 0,67 MB y de 85,74 a 86,19**; el sol, 87,1 con 7 KB (con la
    1.1.3, 82,2 con 7,2 KB); el cohete, de 76,8 a 83,1, y la cara de noto, de 70,3 a 77,8, que pierde un doble borde
    naranja; las fotos, de 19,1 a 21,7 y un 23 % menos de peso. Lo peor, la bandera de Sudáfrica (−0,4, sin nada que
    se vea). Descartados antes de dar con esto: retirar menos (`RETRAER` 0,65: 0,89 MB, pero 85,48 y el sol igual de
    pesado) y simplificar con más tolerancia el contorno que queda cerca de lo retirado (0,64 MB, pero 85,13: vuelve
    el filo oscuro alrededor de la llama del cohete y del humo de la taza).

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
- **Para el texto pequeño**, todo medido con el punto 9 y el 10 (2026-12-09):
  - Bajar el umbral de «mal explicado» de 25 a 12 o 18 para todos los píxeles: marea +5,5, pero café −12 (un borrón en
    una R) y el icono de Apolo −4,5.
  - Todos los pares entre los colores a 8 px: Aldea −10, marea −8 (rompe el borde de las letras con degradado, que
    nunca coincide exacto con un color plano y siempre encuentra un par que «lo explica»). Con los dos colores a 2 px
    en vez de a 1: Aldea de 62 a 43. Uno pegado y otro a 4 u 8 px: marea a 62.
  - Los vecinos puros (no solo los planos) como candidatos: la tarjeta de 64,7 a 80,9 y marea a 84, pero la cara
    sonriente bajaba a 20 con los casi exactos (a 4) y el icono de Apolo −5,6 con los de siempre (a 12): dentro de un
    degradado casi todo es «puro» de algún color.
  - Solo el color de fondo como candidato si está pegado: la tarjeta a 80,7, pero marea −8 y Aldea −5,7.
  - Para el punto 14, meter el fondo y su pareja como candidatos en vez de exigir que expliquen diez veces mejor:
    Aldea a 72, pero la pizza −4,8 (pierde el filo claro de la masa) y librería −2,9, y en marea los píxeles puros del
    degradado pasaban a mezcla y la «M» perdía el degradado. Solo en los píxeles sin ningún plano cerca, o solo si
    la mezcla de antes no llevaba el fondo, o con la pareja entre los colores puros a 3 px: Aldea se queda en 59–61.
  - No tomar como plano un píxel lejos de su color de la paleta, y meter los colores sin píxeles puros (la tinta de un
    texto que nunca llega a pura) en la búsqueda: nada, o peor.
  - Un desvío de 1,5 px o para formas de cualquier tamaño: la moneda −4,4 y Turquía −2,7, que tienen formas grandes y
    suaves.
  - Para la tarjeta, exigir menos error para aceptar un color de trazo fino nuevo (10 o 6 en vez de 20): el gris de
    1 px ya es una mezcla de blanco y azul marino, y no hay tinta que añadir. Y toda la paleta como «cerca» con el par
    limitado a los candidatos: el gris pasaba a azul marino y la tarjeta bajaba a 62.

## Consecuencias

- **Peso**: los 49 dibujos pesan 0,67 MB (Vectorizer.ai, 1,11; con la 1.1.3, 0,57). Con el punto 16 llegaron a 1,00 MB: el 17 quita lo que pesaba sin verse. Bajar el detalle hasta su peso quitaba
  la ventaja: la nota cuesta bytes.
- **Tiempo**: ilustraciones de 0,3 a 0,6 s de media (1,0 como mucho), logotipos de 0,5 a 0,6 s (1,7 como mucho),
  fotos de 2,3 a unos 7 s (8,6 como mucho). Dentro de los objetivos del hito 2 (2 s y 10 s). Los puntos 9 y 10 no
  cambian el tiempo, ni el 11: medidos alternando con el código anterior, de 7,3 a 11,6 s por foto con y sin ellos,
  según la carga del servidor (otros proyectos con Chrome y Node; carga de 8 a 10 en 8 núcleos).
- **Fotos**: de 10,8 a 19,1 de nota media, y de 19,7 a 28,0 MB.
- Quedan **2 casos a más de un punto** de Vectorizer.ai: librería (−1,7) y la pizza (−1,7), que entraron con el
  punto 14 y no tienen defecto que se vea. El cohete pasó por encima con el 15; la bici y el café de OpenMoji, con
  el 16, y el arcoíris se queda a medio punto (−0,5). Con el 13 eran 4.

## Verificación

- **Banco completo** (`laboratorio/vectorizar`, 62 casos, 2026-12-09), los 49 dibujos con referencia (con marea y
  tarjeta, que llegaron después; con los siete primeros cambios y 47 dibujos eran 84,70 frente a 80,77):

  | | Media | A más de 1 punto de Vectorizer.ai | Peso |
  |---|---|---|---|
  | Vectorizer.ai | 80,65 | — | 1,11 MB |
  | Motor de la 1.1.3 | 73,86 | 30 | 0,57 MB |
  | Con los ocho primeros cambios | 84,05 | 8 | 1,05 MB |
  | Con diez | 84,76 | 5 | 1,07 MB |
  | Con once | 85,01 | 4 | 1,06 MB |
  | Con trece | 85,03 | 4 | 1,06 MB |
  | Con catorce | 85,19 | 6 | 0,97 MB |
  | Con quince | 85,43 | 5 | 1,00 MB |
  | Con dieciséis | 85,74 | 2 | 1,00 MB |
  | **Ahora** | **86,19** | **2** | 0,67 MB |

  Pixel art, 100 (igual). Blanco y negro, de 83,2 a 86,1. Texto: café de 8,5 a 84,9 (Vectorizer.ai 65,9), hoja de
  41,7 a 79,2 (75,6), aurora de 60,6 a 77,4 (64,4), librería de 2,1 a 80,5 (79,3), tarjeta de 12,1 a 80,6 (77,6),
  marea de 72,1 a 84,6 (78,1). **Aldea, de 47,2 a 74,2** (Vectorizer.ai 55,5).
- **Con los valores por defecto da exactamente lo mismo** que la mejor variante medida con variables de entorno
  (cero diferencias en nota y bytes en los 62 casos; también tras los puntos 9 y 10; tras el 11, una: el icono de
  Apolo, 70,04 frente a 69,95, porque la variante también ensanchaba la lista de colores cercanos; del 12 al 17, sin ninguna), y quitar las variables de los bucles no cambió nada más que el
  tiempo.
- Las pruebas de `apolo-vector` en verde, incluida la del fondo en degradado partido (que el punto 7 arregla).
- **Visto por el cliente** (galería privada «Apolo frente a Vectorizer.ai», 46 dibujos, con los siete primeros
  cambios): «en general lo veo bastante bien».
- **Aldea, mirado a la vista**: las letras grandes con degradado salen mejor que en Vectorizer.ai (que las pasa a
  bandas) y, desde el punto 14, el texto pequeño sale macizo como el suyo; antes, áspero y con huecos.
- **No comprobado, o peor de lo que dice la nota**: los cuatro casos que baja el punto 14 se miraron en lupa y no se
  ve el defecto salvo en librería; la nota es SSIMULACRA 2, que castiga mucho los artefactos
  pequeños (73 píxeles costaban 9 puntos en la cara sonriente): hay que mirar las imágenes, no solo la media.
