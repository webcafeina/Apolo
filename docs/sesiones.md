# Sesiones

Bitácora: qué se hizo en cada sesión, la más reciente arriba. La plantilla está al final.

---

## 2026-12-10 · La 1.1.4 y la 1.1.5, publicadas

- Al empezar: Security sin novedades (los 7 de Scorecard de siempre). `publicar.yml` (48369079985) acabó en verde
  por la noche: `cli-macos-universal` consiguió máquina al tercer intento, y `adjuntar` y los seis humos pasaron.
- **Borrador revisado** como el de la 1.1.3: 51 ficheros con los mismos nombres, 50 sumas, 20 copias idénticas,
  9 `.sig` y 18 plataformas de `latest.json` válidas (`verificar_firmas.py`), procedencia 51/51, `apolo` y
  `apolo-mcp` 1.1.4 en Linux, y el sol con la CLI de la Release igual byte a byte que la web (SVG, PDF, EPS, DXF).
- **v1.1.4 publicada** a las 08:16 UTC (el sí del cliente, de ayer). Web, Homebrew, registro MCP, recetas,
  Chocolatey y winget (PR #502370) en verde; la web en directo da la 1.1.4 y la guía de vectorizar el 87,2.
- El cliente la vio actualizar en todos sus sistemas **menos en Fedora KDE**: «error al instalar» desde la banda, y
  con `sudo dnf update --refresh` sí. Causa, reproducida en contenedores de Fedora 42 a 45: RPM 6.1 (Fedora 45) no
  instala un paquete con una clave que no conoce, y el `.rpm` instalado a mano nunca la da de alta (→ trampas.md).
- **ADR 0042** (`4c25f00`): con el `.rpm` y dnf, la ventana instala con `pkexec dnf install -y`. El cliente pidió que
  el `.rpm` de la web se actualice «de forma normal y cruzada con la consola». Visto por él en su Fedora KDE con una
  compilación de prueba numerada 1.1.3 (instalada con doble clic en Discover, sin la clave): la 1.1.4 entró desde la
  banda.
- **v1.1.5 publicada** a las 11:16 UTC solo con eso (el cliente: «Saca la 1.1.5 ahora»). Borrador revisado entero;
  todos los canales en verde (winget #502491). Security: tres avisos nuevos de `css-what` (web) → deuda.

---

## 2026-12-09 (tarde) · Vectorizar dado por bueno; la 1.1.4, etiquetada

- **ADR 0041, puntos 15 a 17**: la línea fina del cohete, la costura rosa del arcoíris (una recta de 20 px o más
  manda en su unión con una curva, `06749d0`) y **fuera las piezas de una capa sin ningún píxel de su color**
  (`dca3efb`): cada forma dejaba una copia escondida en las capas de debajo, y el sol de la web pesaba 29 KB. Ahora
  87,2 con 7 KB; los 49 dibujos, **86,19 frente a 80,65** de Vectorizer.ai, 0,67 MB (la 1.1.3, 73,86 y 0,57).
  Por debajo, solo librería y la pizza (−1,7). Base del banco: `final11.csv`.
- Lo del peso se le enseñó al cliente en una sección de la galería («El peso, arreglado», versión 1796835113-0145):
  «todo perfecto». **El cliente dio el vectorizado por bueno** y el sí explícito para publicar la 1.1.4 entera.
- **Versión 1.1.4** (`3e74822`): número, notas (con `serde_json` 1.0.157), medidas y capturas de la web y del README.
  `make comprobar` falló dos veces y se arregló: clippy (`items_after_test_module`, `d814efb`) y la prueba del MCP que
  contaba tres formas (la copia escondida del cuadrado; ahora dos, comprobado con y sin el cambio, `ad1fa58`).
- CI en verde (el run `Web` del push falló en `deploy-pages`, ya visto el 27-nov; la web va con la Release);
  Security sin novedades. **Etiqueta `v1.1.4`**; `publicar.yml` (48369079985) con todo en verde menos
  `cli-macos-universal`, cancelado dos veces por falta de máquinas macOS en GitHub (→ trampas.md). Tercer intento en
  marcha al cerrar; **el borrador sin publicar** (→ estado.md, los pasos de mañana).

---

## 2026-12-09 · Vectorizar al nivel de Vectorizer.ai

- Al empezar: Security sin novedades (los 7 de Scorecard de siempre). Chocolatey aprobó la 1.1.2 y la 1.1.3 el 2-dic;
  la prueba de `choco install` queda aplazada (decisión del cliente). `serde_json` 1.0.157 por tres avisos nuevos
  (`c2916ed`), **para las notas de la próxima versión** (decisión del cliente).
- El cliente pidió llevar vectorizar «al nivel de excelencia de Vectorizer.ai, no solo mejorar el logo para Aldea».
  Pasó por Vectorizer.ai los logos que le preparé (`capturas/vectorizar/`); el banco ganó seis logos con texto
  (`5df739b`) y llega a 49 dibujos con referencia.
- **ADR 0041, catorce cambios** en `crates/vector` (`dc64097` … `b945422`): colores de trazos finos y «fuertes»,
  contorno que conserva la tinta, retirar la capa de debajo, mezclas con el color que las explica, comprobar área y
  desvío de las formas pequeñas, vecinas por contacto en degradados, el par entre toda la paleta, Douglas-Peucker al
  segmento, el radial que no vale deja paso al lineal y el borde de letra pequeña como fondo y tinta.
- **Verificado** en el banco (`laboratorio/vectorizar`, 62 casos): 49 dibujos, **85,19 frente a 80,65** de
  Vectorizer.ai (la 1.1.3, 73,86), 0,97 MB frente a 1,11. Cada cambio, como constante, da exactamente lo mismo que su
  variante con variables de entorno. `make comprobar` y CI en verde en cada subida; Security sin novedades tras cada una.
- **Galería privada** «Apolo frente a Vectorizer.ai» (https://claude.ai/artifact/QfbRtDY7iXSSxnwqxqKcXs), con Aldea a
  petición del cliente: «en general lo veo bastante bien». El punto 14 (texto pequeño de Aldea macizo, a cambio de
  bajar en nota librería, la pizza y los dos cafés sin defecto visible) se le enseñó en una sección «Por decidir» y lo
  aceptó: «es aceptable, mételo ya».
- **Queda** (→ `siguiente.md`): el cohete (−8,6) y el arcoíris (−5,8); luego recuperar librería, la pizza y el café
  de OpenMoji, y la bici. Nada publicado: va en la próxima versión.

---

## 2026-11-27 · La 1.1.2, publicada

- Al empezar (Álvaro): el VPS se reinició el 24-nov y Claude Code pasó a la instalación nativa; nada perdido. Apolo
  no tiene contenedores; la copia semanal a R2 (cron, domingos 04:00) salió bien el 22-nov y está en la lista del
  vigía. Security: dos alertas nuevas de `astro` y su PR #15. Un cambio sin commit en `siguiente.md`: la nota de
  Esfinge del 17-nov, a petición del cliente.
- **Borrador de la 1.1.2 revisado** (el primero con `tauri-action` 1.0: nombre con versión del `.app.tar.gz`, 18
  entradas en `latest.json`) y **publicado** con el sí del cliente; todo al día; Chocolatey 1.1.2 subida.
- `astro` 7.4.7 como commit propio: el PR de Dependabot fallaba por la antigüedad mínima de pnpm (ya no). Las
  pruebas de la web fallaban porque la limpieza del VPS se llevó Chrome de Playwright: reinstalado. `cargo deny`,
  tres avisos nuevos: `cookie` y `url` subidos, `chrono` a las excepciones y a la deuda.
- El despliegue de la web de esos commits falló en `deploy-pages` («No artifacts named github-pages»): con una
  ejecución nueva (`gh workflow run web.yml --ref main`, trampas.md), bien.
- **El cliente comprobó la 1.1.2**: un Apolo 1.1.1 se actualiza solo en macOS y en Windows (`tauri-action` 1.0, bien).
- **La lista de Esfinge**, comprobada punto por punto antes de tocar nada (el cliente: «compruébalo tú antes»):
  pruebas de los cuatro `rellenar.py`, Homebrew que carga cask y fórmula en un Mac antes de empujar (y «sin cambios»
  solo vale si el tap dice la versión), y el marcador del gestor en Windows para Chocolatey (instalador NSIS que lo
  borra al desinstalar; sin ver en Windows hasta la 1.1.3).
- **Descripciones de la web**: las 48 páginas, a ≤160 caracteres; insignia de Glama en el README; envíos repasados
  (open-source-mac-os-apps pide 5 estrellas).
- **Chocolatey y winget solos al publicar** (`canales.yml`). El cliente guardó `CHOCOLATEY_CLAVE` y creó
  `WINGET_TOKEN` (clásico, `public_repo`, sin caducidad: decisión suya). El primer envío a winget falló en la
  validación (ReleaseNotesUrl doble, Moniker en la ficha inglesa, sin cabecera de esquema): corregido y vigilado
  en `make empaquetado`. El segundo abrió el **#491053** (1.1.2); el número no salía del buscador de GitHub
  (tarda), así que el CLA y cerrar el #463314 se hicieron a mano esta vez y el flujo lo saca ya de la respuesta
  de wingetcreate.
- **Actualizar «de forma cruzada»**, como Esfinge (pregunta del cliente): casi todo ya lo cumplía; el hueco era el
  `.deb`/`.rpm` descargado, que `apt`/`dnf` no veían. Ahora dan de alta el repositorio (ADR 0040), probado con los
  paquetes compilados en Ubuntu y Fedora y actualizando desde la 1.1.2 oficial. El `.dmg` con Homebrew se
  descartó (decisión del cliente). Aldea, aplazado.
- **La 1.1.3, publicada** (12:49 UTC, con el sí del cliente): versión, notas y la frase de la web; borrador
  revisado sin nada que corregir. `canales.yml`, en su primer uso real, subió Chocolatey y abrió el PR de winget
  (#491138) cerrando el anterior y firmando el CLA sin ayuda.

---

## 2026-11-13 · La 1.1.1, comprobada

- Al empezar: Security sin nada nuevo. Chocolatey aprobó la 1.1.0 el 12: **subida la 1.1.1** (el clasificador de
  permisos paró el primer intento; el cliente confirmó que se suba como siempre).
- **Comprobación del cliente en su Mac**: la 1.1.1 se actualizó sola, el sol da 80,7 y los contornos con zoom se
  ven nítidos en la ventana de verdad. Apuntado en la ADR 0039.
- **Aldea** (logo del cliente con letras en degradado y texto pequeño): se vectorizaba como foto. La detección pide
  ahora textura además de colores (fotos 0,41–0,66, Aldea 0,056): de nota 18 a 47,7. Limpiar manchas pequeñas,
  probado y descartado (rompía el texto). `afinar` los bordes mal explicados tras los degradados: el banco sube de
  82,55 a 83,50 (varias rutas probadas antes, en la ADR). Añadir los colores que faltan (el gris del texto) no
  casaba con `afinar`: a la deuda, con Aldea (47 frente a 55,4 de Vectorizer.ai, cuyo SVG dejó el cliente).
- **Envíos repasados** (`docs/lanzamiento.md`); el cliente los deja para otro día, mirando antes si han cambiado.
- **SEO**, primera revisión con las capturas del cliente (`docs/seo.md`). Propuse añadir IndexNow y ya estaba en
  `web.yml` desde la ADR 0034 (responde 200): Bing conoce las 46 URL y solo indexa una. Descripciones largas, a la deuda.
- **Rust 1.100** (12-nov) rompió la CI por una regla nueva de clippy en `cjpeg.rs`: arreglado. Disco al 98 % por la
  recompilación: limpiadas las cachés de Docker (compilación) y npm, y los ejemplos viejos de `target/debug`
  (`make limpiar` ya los quita); quedan 54 GB de volúmenes de Docker de toda la máquina, sin tocar.
- **`tauri-action` 1.0** en una rama, compilación de prueba en verde, fusionada; **la 1.1.2** preparada y etiquetada
  (la primera con la acción nueva). El cliente se fue con `publicar.yml` corriendo: revisar y publicar al volver.

---

## 2026-11-12 · La 1.1.0, publicada

- Al empezar: Security sin nada nuevo; `cargo deny check advisories`, bien (el borrador era de hacía dos días).
- **v1.1.0 publicada** con el sí del cliente (`gh release edit --draft=false --latest`, 08:14 UTC). Web, Homebrew y
  Registro MCP en verde; comprobados la web (1.1.0 y las dos guías de vectorizar), APT, RPM, PKGBUILD, el cask, el
  registro de MCP, los enlaces fijos y `latest.json`.
- **Chocolatey 1.1.0** rellenada con `rellenar.py`, empaquetada y subida con `chocolatey/choco` (en
  `~/.cache/apolo-revision/choco110/`); la 1.0.2 se había aprobado el 9-nov. winget, a la espera de #463314.
- Security tras la publicación, igual.
- **La prueba del cliente**, guiada en cuatro partes: actualizar y la pantalla en el Mac; Windows 11 ARM; Ubuntu; y
  los ficheros (SVG, EPS y PDF en Affinity, Figma e Inkscape; el DXF en Inkscape, medido a escala 1:1 frente al
  que sale aquí con la CLI). Todo bien. Preguntó por los repositorios oficiales de APT y dnf: se le explicó lo de
  `docs/distribucion.md` (los propios ya existen; los oficiales, descartados a corto plazo).
- **La 1.1.1**, siete arreglos de la deuda, cada uno con su prueba (comprobada fallando con lo de antes), su
  commit y `make comprobar`: `apolo` sin pánico con la salida cortada (SIGPIPE); «Trazar bordes» partiendo los
  tramos donde dejan de coincidir y pegando los extremos (medido en 22 imágenes: repetido del 7,3 % al 1,6 %,
  extremos sueltos solo en el marco); fotos con la detección por muestra (límite 0,08) y una mediana antes (barrido
  de siete combinaciones en las cinco fotos; el área mínima mayor, descartada: deja huecos); `escribir_sin_pisar`
  con temporal y enlace (y reserva y renombra sin enlaces); contornos en vectorial con Path2D (visto a 109 % y
  1.239 % en el navegador); JPEG con comentario a JXL con pérdida, por PNG y con aviso en la CLI; y el borde sobre
  transparente, que no era el borde (trampas.md): el banco entero antes y después.
- El cliente pidió explicación de la 3 y la 4 antes de decidir, y luego las quiso también.
- **«Publicamos y comprobamos luego»**: notas de la 1.1.1 (es/en), versión, `cargo update -w`, `make cli`, medidas
  (el sol: 80,7, 7.429 B de SVG), `make capturas-web` (80 capturas, bien) y `readme.mjs`, que fotografía la web
  **compilada**: la primera vez salió de la compilación vieja, hubo que `pnpm -C web build` y repetirlo. Commit
  `79bd9f1`, CI en verde, run `Web` cancelado, etiqueta `v1.1.1` y `publicar.yml` (43226672206) corriendo. El cliente
  preguntó si la versión de Mac es Universal: sí (lipo de arm64 y x86_64), nativa en Apple Silicon, sin Rosetta.
- Se fue con la compilación en marcha; se sigue por la tarde (PARADA de estado.md).
- **Por la tarde**: Security igual; `publicar.yml` en verde; borrador revisado entero (sumas, copias, firmas,
  procedencia, binarios y el sol con los bytes de la web) y **v1.1.1 publicada** a las 17:14 UTC. Web, repos,
  Homebrew, registro MCP y enlaces fijos al día. Chocolatey 1.1.1 empaquetada, sin subir hasta que aprueben la 1.1.0.
- Al cerrar: CI de los documentos y Security en verde. El cliente comprueba la 1.1.1 en su Mac el 2026-11-13.

---

## 2026-11-10 (noche) · La 1.1.0, en borrador

- El cliente preguntó si los cuadros merecían ir también en el Estudio: ya los tenía (el comparador es el mismo).
- «Adelante» con la 1.1.0: fusionada `web-1.1.0` (`bf71a19`); versión a 1.1.0, `make cli`, medidas, capturas de
  la web en los cuatro aspectos y las del README de nuevo (`fe3b7bd`); `make comprobar` y CI en verde. El run `Web`
  del push se canceló para que la web no anunciara la versión antes que los instaladores (la web en línea siguió
  sin vectorizar: la guía, 404).
- Etiqueta `v1.1.0` → `publicar.yml` (run 42866701463), todo en verde. Borrador revisado como el de la 1.0.2:
  sumas, copias con nombre fijo, firmas del actualizador comprobadas con la clave pública de la aplicación,
  `gh attestation verify` de los 50, versión de los binarios y el sol vectorizado con el binario de la Release.
- Disco al 93–95 %: `make limpiar` (4,2 GB) y `scripts/limpiar.py` (7,3 GB); queda al 91–92 %.
- **Sin publicar**: el cliente lo deja para mañana. La galería de iconos, borrada a petición suya.

---

## 2026-11-10 (tarde) · Vectorizar: el fondo de cuadros y los iconos de cada sistema

- El cliente preguntó qué deuda quedaba antes de publicar y eligió las dos que se le recomendaron.
- **Iconos**: galería con los candidatos de cada juego, con su licencia
  (claude.ai/artifact/TXPZw3Q2Cixdndaa8dxS7f); el cliente eligió lo recomendado: Fluent `bezier_curve_square` y
  `draw_shape` (solo existen a 20 px: `Icono` usa el de 20 escalado si falta el de 16), Yaru
  `x-office-drawing-symbolic` (Contornos sigue con el propio) y Breeze `draw-bezier-curves` y `snap-nodes-path`.
  Visto a 3× y 4×: el de Yaru salía como un rectángulo vacío porque, al juntar sus tres trazos, tras `z` una `m`
  minúscula es relativa (y tras una `M` mayúscula, los pares siguientes también son absolutos). En la barra se
  parecía al del Estudio (los dos, un paisaje): el cliente lo cambió por el G3, `graphics-symbolic` (un cubo).
- **Fondo de cuadros**: con transparencia, el servicio da el original con su alfa (`Rgba::con_alfa`, que deshace
  el aplanado) y el dibujo pintado sobre transparente (`vista::rasterizar_transparente`); el comparador ya
  ponía su damero. La nota, el mapa y las diferencias siguen sobre blanco. Pruebas en el servicio y en
  `vectorizar.spec.ts`, que con lo de antes falla (0 píxeles de damero en el lado del dibujo). Visto con el
  aspecto propio, Windows, Ubuntu y KDE.
- Deuda: tachadas las dos filas.

---

## 2026-11-10 · Vectorizar, fase 2: el crate, la rapidez y los cuatro formatos

- Al empezar: Security sin nada nuevo (los 7 avisos de Scorecard de siempre); disco al 90 %. @claude ya no
  sale en Contributors ni en la API, pero sí en el recuadro de la portada del repositorio (caché de GitHub).
  Se espera a la subida; si sigue, este mensaje a soporte (support.github.com → Contact support):
  «Stale contributors sidebar on webcafeina/Apolo… the sidebar of the repository home page still shows
  "claude", from commits whose history we have since rewritten. Could you please refresh the cached
  contributors data for this repository?»
- **Hito 1 subido** (`2e11240`), con `make comprobar` entero.
- **Hito 2, rapidez**: medido con cronómetros (en el VPS no se puede usar `perf`), la síntesis era el 97 %
  (19,3 de 20 s en la bandera de EE. UU.). Barrido por filas de submuestras, rejilla con el error de cada
  píxel y rayon en capas, formas y órdenes: **20 s → 1,1 s**; fotos de 1.024 px, ≤ 3,9 s. Una primera versión
  cambiaba la nota en centésimas por el redondeo de la posición de las submuestras: corregido, ahora igual
  bit a bit (prueba `barrido_igual_que_submuestras`). docs/rendimiento.md.
- **Visto de paso**: las fotos vectorizadas pesan 6–9 MB y dan notas muy bajas: a deuda.md.
- **@claude en la portada**: soporte (cuenta gratuita) remitió a la comunidad; según sus hilos, se renombró
  `main` a `main-temp` y vuelta (con permiso del cliente y revisando antes lo que depende de la rama). Se fue de
  la portada. Volver al nombre lanzó Comprobar y Scorecard por push; Scorecard falló por carrera y se relanzó a
  mano (trampas.md). Comprobado después: Pages, reglas, webhook, web, APT y actualizador, como antes.
- **Hito 3, formatos**: SVG, PDF 1.4, EPS 3 y DXF R2007 (tres niveles) desde el `Documento`, con tres estilos.
  PDF y EPS, del mismo contenido. Prueba que rasteriza cada formato y lo compara con el SVG (PDF con
  pdftoppm, EPS con Ghostscript en la CI, DXF con un lector propio). Visto a ojo «trazar bordes»: el contorno
  de la cara salía blanco sobre blanco y se trazaba el marco de la imagen: ahora negro y sin marco.
- **ezdxf** (bloqueado al principio por el control de permisos; el cliente lo autorizó): los 240 DXF del banco,
  sin un error ni un arreglo; queda como prueba (`dxf_valido_para_ezdxf`, con `uvx`, también en la CI).
- **EPS en la CI**: frente al SVG daba hasta 3,1 (suavizado de Ghostscript); ahora se compara con el PDF
  pintado también por Ghostscript (`b847666`), y pasa.
- **Hito 4, núcleo y servicio**: `apolo_nucleo::vector` (modo por nota sobre el detalle, reducción a 2 Mpx,
  enderezar) y el servicio (último dibujo, cancelar, medir, exportar sin revectorizar, `apolo://vector`).
  Deuda nueva: la transparencia se pierde (fondo blanco).
- **Disco al 97 %**: borradas 1.273 copias viejas de `target/debug/deps`, `incremental` y las fotos del banco en
  cuatro formatos: al 90 % (deuda.md).
- **Hito 5, CLI**: `apolo vectorizar` con todas las opciones y `docs/cobertura-vectorizar.md`. Probándola con
  imágenes del banco: más detalle no siempre da más nota (la búsqueda elige el más ligero que llega, o el de
  mejor nota) y con colores limitados ya no hay degradados (azul y rojo separados se fundían en uno).
- **Transparencia** (el cliente la pidió antes de la pantalla): lo transparente es un «color» que va abajo y no
  se dibuja. Pruebas propias; el banco, idéntico.
- **Hito 6, MCP**: `vectorizar_imagen` (duodécima), con traducciones, catálogo y pruebas. README y web siguen
  con «once herramientas» hasta la 1.1.0.
- **Hito 7, la pantalla «Vectorizar»**: sección propia con el comparador, el modo «Contornos» (trazados y nodos
  pintados en Rust), el panel en tres grupos y la exportación a los cuatro formatos; órdenes de la ventana y de
  `apolo-dev`; `pruebas/corpus/logo.png` hecho a mano; e2e en claro y oscuro. Mirando las capturas: la
  cabecera no cabía con cuatro modos (ahora, iconos) y dos `id` repetidos rompían etiquetas. El cliente
  preguntó por «Abrir otra…» en macOS: su margen es el del Estudio (falsa alarma mía), pero a 900 px la barra
  de estado no cabía y las consultas `@container` de macOS no se cumplían nunca, también en el Estudio
  (trampas.md). El logo de pruebas, en `pruebas/vector/` (en `corpus/` cambiaba la cuenta de Lotes).
- **Degradados** (el cliente eligió arreglarlo antes de la web): el icono de Apolo daba 11,9 (fondo en dos
  franjas, sol en anillos). Arreglado el fondo (degradado sobre la unión con un vecino): 55,7, sin cambiar las
  otras 53 del banco; el icono entra al banco. Separar por zonas, probado y descartado (peor nota). El sol, a la
  deuda. El cliente decide que la prueba en sus máquinas y la web vayan con la 1.1.0 (rama `web-1.1.0`), y
  para la web, «un ejemplo que no dé problemas»: el sol en colores planos (`pruebas/vector/apolo-plano`, 80,3
  sobre blanco, 71,3 con transparencia; también en el banco).
- **Hito 8, la web**, en la rama `web-1.1.0` (subida; no se publica hasta fusionarla en `main`): guía, portada,
  CLI, preguntas, `llms.txt`, doce herramientas y las 80 capturas de nuevo más la de Vectorizar. Vista en el
  navegador. Las cifras de siempre, idénticas al volver a medir.
- **Disco**: otra vez al 96 % por las compilaciones del día; las copias viejas de `target/debug` (1.096) y
  `incremental`: al 91 %. Propuesto al cliente un `make limpiar`.
- **`make limpiar`** (el cliente dijo sí): `scripts/limpiar.py`, con `--ver`; liberó 3,6 GB.
- **Hito 9, preparado** en `web-1.1.0`: notas de la 1.1.0, README con capturas nuevas y la skill del plugin.
  Los pasos del día de publicar, en estado.md.
- **No verificado**: los tiempos en un Mac; el DXF y los demás en programas de verdad; la herramienta con un
  agente de verdad; la pantalla en la ventana de verdad.

---

## 2026-11-09 · Vectorizar: investigación y banco de pruebas

- Al empezar: CI del viernes en verde, Security sin nada nuevo; las publicaciones de Álvaro, subidas;
  @claude sigue en la página del repositorio (borradas las 5 ramas viejas de Dependabot; si sigue, soporte).
- **Anthropic rechazó el plugin**: «Local MCP servers accepted only from Verified organizations», sin
  documentar. Pregunta enviada a directory@anthropic.com. Disco: del 89 al 85 % (fotogramas de los vídeos
  de la web, la Release 1.0.2 bajada y compilaciones viejas).
- **Vectorizar** (plan aprobado; ADR 0038): investigación pública de Vectorizer.ai (web, API, opciones) y
  de lo libre (VTracer, Potrace, resvg, PolyFit…); laboratorio con 53 imágenes libres y 10 motores; el
  cliente subió 20 imágenes a Vectorizer.ai y bajó sus SVG. Nuestro motor pasó de 71,6 a 80,6 de nota
  (Vectorizer.ai, 83,1) a fuerza de hipótesis medidas: mezcla de colores en el borde, contorno por debajo
  del píxel, polígono primero, círculos con cuatro arcos (trampas.md) y suavizado por proporción de
  colores intermedios (trampas.md).
- Después de subir: elipses (Halíř y Flusser), puntas finas validadas con el suavizado y la comprobación en
  Chromium (diferencia de hasta 3 puntos con resvg). 80,7 frente a 83,1. Las estrellas pequeñas siguen
  siendo lo que más falta (ADR 0038). `apolo medir | head` cierra con pánico: a deuda.md.
- **El cliente decide (2026-11-09)**: fase 2 adelante, mejorar antes el motor y mantener su suscripción a
  Vectorizer.ai (es personal). Motor: ajuste por síntesis, orden de capas por imagen, contorno suavizado
  (Taubin) y degradados con fusión de colores: **81,9 frente a 83,1**, 7 de 18 (ADR 0038).
- **Fase 2 (plan aprobado; ADR 0039)**: hito 1, el motor como crate `crates/vector`, igual de bueno que en el
  laboratorio (81,9); fotos detectadas por colores distintos por píxel (de 23 min a 7 s); pixel art con
  trazado propio; sin Potrace, VTracer ni nalgebra. En el banco, `APOLO_MOTORES` y `APOLO_TIPOS`. Lo lento
  es `motor::pintar` (10 s por orden en EE. UU.): hito 2.
- **Tres avisos nuevos de RustSec en `rmcp` 3.5.1** (cliente OAuth y transportes HTTP; Apolo no los
  compila): `rmcp` sube a 3.9.0, con las pruebas del MCP y el catálogo iguales (ADR 0023).
- **No verificado**: los SVG en Illustrator o Inkscape; imágenes grandes; transparencias.

---

## 2026-11-06 (tarde) · La navegación de la web

- El cliente vio que páginas interesantes casi solo salían en el pie, y que en el móvil no había menú.
  Eligió las tres mejoras: un **bloque de seis tarjetas** en la portada, **menús** Descargar, Usar y
  Aprender (con `<details>`, sin JavaScript para abrir) y **pie por columnas**. La lista de enlaces es
  una sola, `web/src/i18n/navegacion.ts`.
- Decidido con el cliente en la galería: «Descargar» en infinitivo, como Usar y Aprender, y **en el
  móvil conviven el botón amarillo y la hamburguesa, con el idioma dentro del menú**.
- **Fallo que solo se vio en la web real**: la primera vez, el aviso de cookies tapaba medio menú del
  móvil, y como el menú cabía en la pantalla ni se podía desplazar. Con un menú abierto, la cabecera
  pasa ahora por encima (trampas.md). Hay prueba de primera visita, y se comprobó que falla sin el arreglo.
- Después, en el menú del móvil: los cuatro epígrafes (Descargar, Usar, Aprender y Novedades) iguales y
  mayores, las entradas más pequeñas, y ESP / ENG en una pastilla. En Preguntas, «¿Quién hace Apolo?»
  dice que lo desarrolla Álvaro Cabezas Campos, con enlace a su LinkedIn.
- Con el menú más bajo, el final del aviso de cookies asomaba por debajo: se oculta mientras el menú está
  abierto. Ese despliegue se atascó en Pages (trampas.md) y hubo que lanzar otro a mano.
- LinkedIn de Webcafeína, programado por Metricool para las 15:00: Nacho lo conectó a la marca.
- Verificado: `make comprobar`, las pruebas de navegador (axe incluido) y la web real con Chromium,
  en 1280 y 390 px.
- A las 15:00 salieron Instagram, Facebook y LinkedIn de Webcafeína (el cliente lo confirmó), y a las
  15:05 el reintento publicó el último retoque, comprobado en la web real. Se quitó `web/public/redes/`.
- Lámina 7 de las cuentas de Álvaro, sin nombrar a GitHub, a petición suya: solo esa, en sus tres versiones.
- **No verificado**: en un móvil de verdad, con su letra (las medidas son con la del VPS, más ancha); que
  Álvaro haya subido las suyas.

---

## 2026-11-06 · Sin firma de Claude, y el carrusel de Apolo en redes

- Al empezar: Security sin nada nuevo. Uptodown rechazó la ficha de Windows sin decir el motivo
  (`docs/lanzamiento.md`); MacUpdate, con su web caída; Softpedia, sin publicar.
- **Plan aprobado** para una sola publicación en carrusel: Webcafeína (Instagram y LinkedIn) y Álvaro
  (Instagram, Facebook y LinkedIn), en blanco y dorado claro. Detalle en
  `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md`.
- **El historial, sin la firma de Claude** (ADR 0037): 253 commits y las 36 etiquetas reescritas, y los
  hashes de los documentos cambiados. Comprobado antes de subir (mismos árboles, autor y fechas) y
  después: CI en verde, Security sin nada nuevo, 36 Releases, enlaces fijos, `latest.json` y
  procedencia bien. **@claude seguía en la lista de colaboradores** al cerrar.
- **El carrusel**: una sola publicación de 10 láminas (el máximo de Instagram por Metricool), en
  cuaderno, blanco y dorado, con el logo normal, y todos los enfoques juntos. Decidido con el cliente,
  lámina a lámina: «sencillo, privado y gratis» (no «soberano»), sin insistir en la web ni en comprimir,
  y en singular en las cuentas de Álvaro. Instagram y Facebook de Webcafeína programados para las 15:00
  (con su mención); LinkedIn, a mano por Nacho; Álvaro sube los suyos. Galería borrada al cerrar, a
  petición del cliente; las fuentes y las láminas siguen en `capturas/cliente/redes/`.
- **No verificado**: que las publicaciones salieran bien a las 15:00; que @claude desaparezca.

---

## 2026-11-05 · La 1.0.2, de mantenimiento

- Al empezar: Security sin nada nuevo. Chocolatey aprobó la 1.0.1; Product Hunt, un voto y sin
  comentarios (el cliente lo deja así); el plugin, «En revisión» en Anthropic. Una aplicación OAuth
  más en GitHub, Arcade.dev Sign In, para quitar con las otras.
- **Copias con nombre fijo** en cada Release (`5438b8b`): `empaquetado/nombres-fijos.py` en
  `publicar.yml`; la web, APT/RPM y las copias de seguridad siguen con los nombres con versión.
- **Mantenimiento**: las acciones a sus últimas versiones (`5bc8426`), menos `upload-pages-artifact`
  (la v4 deja fuera `.well-known/`: trampas.md) y `tauri-action` (la 1.0 cambia mucho: otra versión);
  npm al día con TypeScript 6 (`02d1d8a`; la 7 no la admite @astrojs/check); 13 menores de Rust
  (`5f375a3`). En Windows, la equivalencia con avifenc, cjxl y cwebp, que ya existía pero solo
  informaba, ahora falla si hay una diferencia, con 32 casos (`2dec05b`).
- Tropiezos: Astro 7.4.2+ pide Node 22.23.4 y el `PATH` del VPS ponía la 22.23.1; la 22.23.4 traía
  pnpm 9 (trampas.md). Playwright 1.64 dejaba navegando el clic de descarga en una prueba de la web
  (`50d9c75`).
- Verificado: `make comprobar` y `make equivalencia` (todo igual: cwebp 1015, cjpeg 816, oxipng
  351, avifenc 376, cjxl 280, qoiconv 13, ssimulacra2 56); compilación de prueba de `Publicar`
  (42017441393) con los seis humos (Windows 32/32); **la 1.0.2** (`7af918f`, publicada a las 12:47
  UTC) con el borrador revisado: 50 ficheros, 49 sumas, **19 copias idénticas**, 16 firmas,
  procedencia 50/50, `apolo` y `apolo-mcp` 1.0.2, AVIF 5/5 con avifenc. Web, APT (un paquete por
  arquitectura), RPM, PKGBUILD, Homebrew y registro de MCP al día solos; los enlaces fijos dan la
  1.0.2. Chocolatey 1.0.2 subida a mano.
- **El cliente vio el aviso y actualizó sus Apolo a la 1.0.2.**
- Abierto: los enlaces fijos en los directorios (mañana, el cliente);
  `tauri-action` 1.0; el veredicto de Anthropic; las aplicaciones OAuth.

---

## 2026-11-03 · Product Hunt, los directorios al día y Apolo como plugin de Claude

- Al empezar: la pestaña Security sin nada nuevo (los 7 de Scorecard). El lunes 2 no hubo sesión;
  su plan se hizo hoy. Product Hunt salió a las 9:01 (https://www.producthunt.com/products/apolo?launch=apolo),
  con el primer comentario puesto y sin comentarios de otros por la mañana.
- **Correo**: Chocolatey aprobó la 1.0.0 el 31 y **se subió la 1.0.1** (sumas comprobadas; en
  moderación); mcpservers.org y SaaSHub, aprobadas; Glama, en la 1.0.1 sola. La prueba del tap de
  Homebrew fallaba desde el 30 por la regla `Homebrew/OSDependsOn`: `depends_on :macos` en el tap y
  en la plantilla (`fd26700`), tap en verde.
- **Con el cliente, guiado**: las seis «Suggest alternative» de AlternativeTo, los correos de
  verificación (todos), la respuesta a Frank de Glama (que también mantiene awesome-mcp-servers) y
  **mcprush reclamado**: insignia en los README (`323b710`), textos nuevos, nada de cobrar ni alojar;
  sus 12 avisos de seguridad son de herramientas de desarrollo y pruebas, no del servidor. Las
  aplicaciones OAuth de MCP So y OpenAlternative, para más adelante.
- **Apolo como plugin de Claude** (ADR 0036, `aca11f6`): lanzador en Node que usa el `apolo-mcp`
  instalado y, si no está, explica cómo instalar Apolo (sin bajar nada, decisión del cliente); el
  plugin con su *skill* en `empaquetado/claude/apolo` y el marketplace `webcafeina` en la raíz;
  `make plugin` en `make comprobar`; la **página de privacidad** del programa en la web, con los
  textos aprobados por el cliente. **Smithery se quitó el mismo día** (`5bf4e9a`): cerró cuentas,
  claves y API el 31 de octubre (ahora es de Arcade.dev); la clave se borró.
- Verificado: 9 pruebas del lanzador y `claude plugin validate --strict`; con `claude -p
  --plugin-dir` sin Apolo (explica cómo instalarlo) y con el `apolo-mcp` de la CLI 1.0.1 (responde);
  **en el Mac del cliente** (Apolo 1.0.0): 11 herramientas, la *skill* sola y una conversión a AVIF.
  **Enviado al directorio de Anthropic**, con *webhook* y publicación automática: la validación no
  bloquea nada; el revisor verá el guion en Node, un falso positivo de credencial y el parecido de
  `apolo` con Apollo (si pone pegas, `apolo-image-optimizer`).
- Abierto: el veredicto del revisor; el plugin en Windows y sin Node; Product Hunt durante el día;
  winget, awesome-mcp-servers#17812, open-source-mac-os-apps#1878, mcp.so#6439, Uptodown, Softpedia,
  MacUpdate, MajorGeeks y la prensa, sin respuesta.

---

## 2026-10-30 (tarde) · La 1.0.1, de seguridad

- Subido lo de la mañana (`d5a13ec`) tras `make comprobar`. La pestaña Security trajo **tres
  avisos nuevos de `zip`** (GHSA-m665-v7pm-7grj crítico, GHSA-q7v9-x93c-xqv3, GHSA-8hxf-qr8p-62x4),
  los mismos que `deny.toml` ya ignoraba. Con el sí del cliente: `tauri-plugin-updater` 2.14.1 y
  `apolo-mcpb` a `zip` 9, fuera las excepciones (`d8a79d0`); las 6 alertas se cerraron solas.
- Repaso de lo desactualizado, a petición del cliente: libheif 1.23.7 (seguridad, 14 graves),
  libpng 1.6.58 (cuatro CVE), Tauri 2.12.5 y las menores de Rust y npm (`59c9d05`). zlib 1.3.2 no
  entra (su CMake choca con el de libjxl: trampas.md, deuda) y aom no se toca (la fija libavif).
  Las acciones de GitHub y los saltos mayores de npm (TypeScript 7, `@types/node` 26), para otra
  tanda.
- Verificado: `make comprobar` y `make equivalencia` (cwebp 1015, cjpeg 816, oxipng 351, avifenc
  376, cjxl 280, qoiconv 13, ssimulacra2 56, todo igual); `Publicar` de prueba en los seis objetivos
  con humo; la **v1.0.1** (`b88847e`) publicada a las 18:46 UTC con el borrador revisado (30 sumas,
  16 firmas, procedencia 30/30, `apolo` y `apolo-mcp` 1.0.1, libpng 1.6.58 en el binario, libheif
  1.23.7 por el submódulo de la etiqueta, una HEIC del iPhone convertida, AVIF 5/5 con avifenc); web,
  APT, RPM, Homebrew, PKGBUILD y registro de MCP al día solos. **El cliente actualizó desde la 1.0.0
  en el Mac, Windows y Ubuntu con el aviso, y Arch por `pacman`.**
- Glama, a la última versión sola (pasos con `releases/latest/download` y Auto-Release); release
  0.1.1 de Glama, nota A en las tres.
- **No verificado**: la AppImage actualizándose; Chocolatey 1.0.1 (403 mientras la 1.0.0 espera
  moderación).
- Disco: llegó al 89 % con tres compilaciones en frío; limpiado a 81 % (copias viejas de
  `target/debug/deps`, `incremental` y las compilaciones de C de días anteriores).

---

## 2026-10-30 · La fase comercial: directorios, listas, MCP, prensa y Chocolatey

- Al empezar: la pestaña Security sin nada nuevo y la CI de `da78fc4` en verde. Disco del 88 % al
  84 % (copias viejas de `target/debug/deps` e `incremental`).
- **CLA de Microsoft firmada** en winget-pkgs#463314 con el sí del cliente; se quitó `Needs-CLA`.
- **Guiados, con la cuenta del cliente**: AlternativeTo (en revisión), Product Hunt (programado para
  el martes 3 de noviembre), Glama (Add Server, los campos del Dockerfile, «Make Release» y nota A),
  mcpservers.org, el correo al GitHub MCP Registry, Uptodown (Windows y Mac), SaaSHub, Softpedia
  (Windows y Linux), MajorGeeks (por correo), MacUpdate y la nota de prensa a Genbeta y Xataka.
  Material en `capturas/cliente/lanzamiento/` (fuera de git): logos de 240, 256 y 512, capturas en
  PNG, galería de 1270×760, imagen destacada de 1024×500 y vídeos.
- **Desde la cuenta de Webcafeína**: open-source-mac-os-apps#1878, awesome-mac#4070 (en sus cuatro
  README), chatmcp/mcpso#6439 y la insignia de Glama en awesome-mcp-servers#17812 (`92dcc68`).
- **Chocolatey**: paquete nuevo en `empaquetado/chocolatey/` (plantillas y `rellenar.py`, como
  Homebrew y AUR), empaquetado y subido **sin Windows** con la imagen `chocolatey/choco`; la clave,
  en `~/.config/apolo/chocolatey.key`, guardada por el cliente por SSH. En moderación.
- **Smithery, investigado a fondo** (su CLI y su SDK): un solo `.mcpb` por versión y sin
  `platform_overrides`, así que se aplaza y se hará con un lanzador junto con el plugin
  (`docs/distribucion.md`, deuda).
- Verificado: el Dockerfile de Glama con `docker build` y `initialize` + `tools/list` (11
  herramientas) sobre bookworm y trixie, con la misma base que genera Glama; las sumas de los
  ficheros subidos a Uptodown contra `SHA256SUMS.txt`; `choco pack` sin errores; todas las URL que
  se dieron en los formularios.
- **No verificado**: el paquete de Chocolatey instalado en un Windows (lo prueba su verificador en
  x64; ARM64, sin ver); la ficha de Windows de Uptodown, que salía vacía al editarla en revisión.
- Descartados: Awesome-Linux-Software (archivada), OpenAlternative (50 estrellas) y LibHunt (sin
  formulario).

---

## 2026-10-27 (tarde y noche) · S5, copias de seguridad, el cambio de web y la 1.0.0

- **S5** (`503198d`): README con lo que se busca y «Verificar la descarga», plantillas de incidencias,
  Discussions, `mcp.yml` para el registro oficial de MCP y `docs/lanzamiento.md` y `docs/seo.md`.
  El cliente dio de alta Bing Webmaster Tools; GA4 ya trae el canal «AI Assistant».
- **Copias de seguridad** (ADR 0035): claves cifradas en R2 y en el Mac del cliente (frase en su
  Coda, probada por él), copia semanal y ensayo mensual, con healthchecks.io.
- **El cambio de web** (`9de0fa6`): `sitio/` → `web/`, la web vieja fuera y `web.yml` solo al
  publicar hasta la 1.0.0.
- **v1.0.0 publicada (18:05 UTC)**: Publicar en verde a la primera; borrador revisado entero, con la
  procedencia de los 22 ficheros verificada; al publicar, la web nueva en el aire (comprobada en un
  navegador con GTM y GA4 de verdad, sin violaciones de CSP), IndexNow 202, el registro de MCP y
  Homebrew. El cliente envió el sitemap a Search Console y Bing.
- **Después**: `.pyc` fuera, `llvm.sh` guardado en `.github/`, CodeQL limpio (`iconos.mjs` usa el SVG
  tal cual: quitar HTML con expresiones regulares siempre le parece incompleto), Dependabot en pausa
  y sus PR cerrados, `web.yml` otra vez con `push`, la página «Mapa del sitio» (XSLT se va de los
  navegadores), `scripts/seguridad-github.sh` en la rutina de cada sesión y cada subida, y el `gh` del
  VPS al día desde el repositorio oficial (lo puso el cliente).
- Verificado: `make comprobar` y `make web-e2e` antes de cada subida, CI en verde, la pestaña
  Security sin nada de CodeQL ni Dependabot. Quedan 7 avisos de Scorecard sobre el repositorio
  (edad, revisión por PR, fuzzing, insignia de buenas prácticas).
- **Envíos** (con su sí): awesome-mcp-servers#17812 y microsoft/winget-pkgs#463314 (con komac). Esperan:
  winget, la CLA de Microsoft; awesome-mcp-servers, la ficha en Glama. El directorio de Claude ya
  no acepta `.mcpb`: Apolo irá como *plugin*. Reddit y Show HN, de momento no.
- **Dónde más estar**: investigación de tiendas, gestores de paquetes, directorios y catálogos de
  MCP, en `docs/distribucion.md`, con la recomendación (ya, más adelante y descartar).
- Abierto: AlternativeTo y Product Hunt, la CLA, Glama, los «ya» de `docs/distribucion.md`, el
  *plugin* de Claude y la primera revisión de `docs/seo.md`.

---

## 2026-10-27 (mañana) · GA4, GTM, Search Console y repositorio; seguridad y SEO (S1 a S4)

- **Guiando al cliente**: GA4 en cuenta propia «Apolo» (`G-H6S6RHHPY7`; la primera propiedad se
  creó por error en la cuenta de otro cliente y se borró), GTM `GTM-KJ4MVVRP` (variable `GTM_ID`
  del repositorio), Search Console con la propiedad de dominio `webcafeina.com` y la de
  `apolo.webcafeina.com` vinculada a GA4, y el repositorio con descripción, web y etiquetas sin
  Squoosh, más la imagen social.
- **Plan nuevo (ADR 0034)**, en modo plan: seguridad y posicionamiento en buscadores e IAs antes de
  la 1.0.0. S1 (repositorio y CI), S2 (Cloudflare, CSP, descargas verificables), S3 (SEO técnico,
  `llms.txt`, IndexNow) y S4 (guías y comparativas) hechos y subidos.
- **Verificado**: `make comprobar` (ya con zizmor y `cargo deny`) y `make web-e2e` (59, con axe en
  las 43 páginas) antes de cada subida, y CI en verde; cabeceras, repositorios y rastreadores con
  `curl` a través de Cloudflare; la CSP con una prueba que simula GTM y GA4 y bloquea un script
  ajeno.
- **No verificado**: la procedencia firmada de la Release (sale con la 1.0.0), la renovación del
  certificado de GitHub con Cloudflare delante (diciembre) y los datos estructurados en la prueba de
  resultados enriquecidos de Google (cuando la web esté en el aire).

---

## 2026-10-26 (noche) · La web nueva, revisada por el cliente: el aviso de cookies

- **El aviso tapaba el botón de descarga** en portátiles: en pantallas de 1000 px o más pasa a ser
  una tarjeta de 360 px abajo a la izquierda (`f704677`). A 1280×800 queda a 40 px del botón;
  medido con Playwright, también en 1366×680, 1440×760 y 1920×950.
- **Galería de revisión** para el cliente (artefacto, borrado al cerrar): portada en Mac, Windows
  y KDE, descargas, páginas, aviso y móvil. Su única pega: el aviso no debe decir para qué se mide
  («¿Medimos las visitas?»). Ahora es genérico: «Esta web usa cookies», cookies propias necesarias
  y de terceros con fines analíticos (`9dbdadf`, es y en).
- Verificado: `make comprobar` y `make web-e2e` (34) en local; `Comprobar` de CI en verde con
  `f704677`, con `web-e2e` por primera vez en CI. El de `8669c4d` se canceló al subir otro commit
  (la concurrencia de `comprobar.yml`). El de `9dbdadf`, en marcha al cerrar.
- Abierto: GTM con GA4, Search Console y `gh repo edit`, mañana con el cliente guiado paso a paso;
  luego F10 y la 1.0.0 (estado.md).

---

## 2026-10-26 (tarde) · La web nueva, terminada en sitio/

- Capturas y vídeos definitivos, repetidos enteros (se habían parado a mediodía). El WebP a 2560 px
  se quitó (19 MB para los pocos navegadores sin AVIF): las capturas pesan 30 MB. Los vídeos en
  inglés fallaban porque apolo-dev arrancaba en español (`VIDEO_IDIOMA` en playwright.config.ts).
- Pruebas de navegador en verde tras tres arreglos: un `astro preview` de la mañana seguía vivo con
  su candado (`--ignore-lock`); los bloques de órdenes, enfocables (`tabindex`); la prueba del
  parpadeo, rehecha (trampas.md). axe, con «reducir el movimiento».
- Imágenes del README con `herramientas/readme.mjs`. ADR 0033, deuda y trampas al día. El
  `web.yml` nuevo, escrito en `.github/web-nuevo.yml` para el cambio (F10).

---

## 2026-10-26 (mediodía) · La web nueva: portada, páginas, SEO, cookies y README

- **F3** (`85c3822`): Astro en `sitio/`, `css_web()` en crates/tema, `release.ts`, `plataforma.ts`,
  `make web` en `make comprobar`. Una lección: un commit con heredoc partió la cadena de órdenes y la
  segunda línea se ejecutó con clippy fallido (no subió nada); el mensaje va ahora a un fichero
  (memoria `comprobar-antes-de-subir`).
- **F4** (`56957fb`): la portada con el estilo de Apple y «las dos»; galería para el cliente (artefacto, borrado al cerrar). El cliente: «Adelante, se revisará cuando
  esté terminada».
- **F5 a F9, sin subir** (estado.md dice qué falta): capturas y vídeos definitivos en marcha,
  páginas, SEO, GTM con el aviso propio, iconos e imagen social, README nuevo, pruebas de navegador
  escritas, `oro_texto` en la paleta.

---

## 2026-10-26 (tarde) · La fase comercial: plan, prototipo y Squoosh fuera de la app

- **Plan** en modo plan, con cinco rondas de preguntas: web en Astro, detección de sistema, SEO, GTM
  con banner propio, README comercial, Squoosh fuera de lo público y la 1.0.0 con la web (ADR 0033).
- **Prototipo** (F1, artefacto borrado al cerrar la sesión): 3 estilos × 4 portadas, capturas al día de las cuatro vistas,
  comparador con la máscara de oro de Micenas (CC0; a 1600 px y nota 80, PNG 3,3 MB → AVIF 378 KB)
  y un borrador de vídeo grabado con Playwright (cursor dibujado) y pasado por ffmpeg. **El cliente
  eligió el estilo Apple y la portada «las dos»**.
- **F2**: Squoosh fuera de la app y los paquetes (lista en la ADR 0033), `publico.test.ts`, el fondo
  del `.dmg` rehecho (`rasterizar.mjs` con filtro), y `?fondo=transparente` y `CAPTURAS_ESCALA` para
  las capturas de la web.
- **El disco** se llenó otra vez (2,7 GB libres): `target/debug/deps` tenía 43 GB de copias viejas;
  se borraron y quedaron 47 GB libres (deuda.md).

---

## 2026-10-26 (mañana) · Sin prueba guiada final; macOS en el idioma de Apolo

- **El cliente descarta la prueba guiada final**: con las 0.13 a 0.18 ya ha visto Apolo en todos sus
  sistemas. Lo que salga, con revisiones puntuales y el uso; el MCP en Windows y Linux, Cursor y VS
  Code, también. ADR 0024 matizada y su línea en decisiones.md.
- **macOS: el menú de arriba y el diálogo de abrir, en inglés** con el Mac en español. El menú era
  el de Tauri (`Menu::default`, textos en inglés): ahora uno propio con `tr!` en `menu_macos.rs`,
  que se rehace al cambiar el idioma (`poner_idioma`). Los diálogos los pone AppKit en el idioma de
  la aplicación, y el `.app` no declaraba ninguno: `src-tauri/Info.plist` con
  `CFBundleLocalizations` (es, en; inglés de reserva) y `es.lproj`/`en.lproj` en
  `bundle.macOS.files`. En Windows y Linux los diálogos ya salen en el idioma del sistema y no hay
  menú. **Sin ver en un Mac** (no se compila aquí). Trampa nueva.
- **El AUR**, mirado a petición del cliente: el registro sigue cerrado (la página tiene ahora un
  filtro contra bots; ni noticias de Arch ni `aur-general` anuncian la reapertura). La vía es
  escribir a accountsupport@archlinux.org.
- **Deuda obsoleta**: saldadas las compilaciones sin abrir, Ubuntu 26.10, el interruptor de macOS y
  el editor de Windows; anotados KDE y Arch vistos, el AUR cerrado y el MCP, Cursor y VS Code con el
  uso. Fila nueva: el menú y los diálogos de macOS.
- **v0.18.3 publicada** a las 10:02 UTC, con el sí del cliente: `Publicar` 40297208352 en verde a la
  primera y el borrador revisado entero; el `.app` lleva los `.lproj` y `CFBundleLocalizations`.
  El cliente la vio en su Mac, con el menú de arriba y el diálogo de abrir en español: «Todo
  perfecto».

---

## 2026-10-26 · La v0.18.2, publicada

- `Publicar` 40118422741, lanzado el sábado sin esperar, acabó en verde en todo: el cambio de
  `ventana_macos.rs` compila en macOS.
- Borrador revisado entero (sumas, firmas, `latest.json`, versiones, DLL, manifiesto, AVIF 3/3,
  `.deb` y `.rpm`) y **v0.18.2 publicada a las 07:51 UTC**, como pidió el cliente.
- El cliente la vio actualizada, con la barra lateral de macOS junto a Finder: «Todo perfecto».
- **Lo siguiente**: la prueba guiada final y la 1.0.0.

---

## 2026-10-24 (noche) · Antes de la prueba guiada final: macOS y Windows

- **macOS claro: los iconos de la barra lateral, apagados.** `--oro-trazo` es el oro oscurecido
  hasta 3:1 y se volvía verde oliva (`#967624`). Cuatro capturas
  (un artefacto con cuatro capturas, borrado a petición suya el 2026-10-24); el cliente eligió el oro intermedio
  `#d99a00` (1,7:1), sabiendo que baja de 3:1. Va en `--oro-lateral` (sistema-macos.css), solo
  para esos iconos; `--oro-trazo` sigue a 3:1 para el candado. En oscuro, el de la marca. ADR 0028
  matizada; prueba en macos.spec.ts.
- **Windows: la bienvenida del Estudio** seguía a todo el ancho, con el título más a la izquierda
  que en Lotes, Presets y Ajustes: ahora en la misma columna centrada de 1000.
- El cliente preguntó si la transparencia de la barra lateral de macOS es la nativa: sí, es el
  `NSGlassEffectView` de Apple (Liquid Glass) detrás de la ventana, o el material `Sidebar` antes
  de macOS 26; la barra lateral es transparente y lo deja ver. Luego comparó en su Mac Apolo con
  Finder sobre una terminal oscura: la de Apolo, `#8c8fa0`; la de Finder, `#e7e7ea`.
  `NSGlassEffectView` es el vidrio de los controles flotantes; la barra lateral de Finder es la de
  un `NSSplitViewController`, que la página web no puede usar. Se pasa la ventana al material de
  barra lateral (`NSVisualEffectMaterial::Sidebar`) en todas las versiones; el vidrio de los
  controles sigue en macOS 26+ (detectado por la clase `NSGlassEffectView`). ADR 0028 matizada.
- **v0.18.2**, pedida por el cliente para verlo actualizando: los iconos, la bienvenida de Windows y
  el material. **No verificado** hasta que lo vea en su Mac: si el material de barra lateral queda
  como Finder en macOS 26/27; si no, un velo claro encima.

---

## 2026-10-24 (tarde) · La v0.18.0 probada: tres arreglos

- El cliente actualizó a la v0.18.0 en todos sus sistemas menos Arch: «todo perfecto», salvo tres
  cosas, ya arregladas sin versión todavía:
  - **«Partir de» no decía el preset guardado** que se había aplicado (los de cwebp sí, porque van
    en `webp.preset`). Cada lado guarda ahora `partida`: se pone al aplicar un preset guardado
    (desde el Estudio o desde Presets), al guardar uno, y se quita con uno de cwebp. Se enseña
    mientras el preset exista y el lado siga en su formato.
  - **El panel de Windows medía 320** (el de WinUI, el 25 % de la ventana de 1280): ahora 240, como
    la barra lateral de macOS. La animación sigue en 200 ms con la curva de Fluent.
  - **Lotes, Presets y Ajustes iban a la izquierda en Windows** (como la Configuración de Windows
    11): ahora centrados, con el título en la misma columna de 1000 (`padding-inline` en la cabecera
    y el contenido de las secciones con `.panel-ajustes`). ADR 0027 matizada.
- Verificado: e2e de presets y de Windows (con una prueba nueva del centrado), `make comprobar` y el
  e2e entero (149) en verde; capturas a mano de Lotes y Ajustes en Windows.
- **Arch, probado**: máquina virtual de Arch Linux ARM en VMPal, montada desde un live de Fedora
  KDE (el `.tar.gz` de archlinuxarm.org extraído en `/dev/vda`, `systemd-boot` en una ESP de 1 GB,
  `plasma-meta` y `sddm`). Tras instalar KDE hubo que pasar la red a NetworkManager (el sistema base
  trae `systemd-networkd`). La v0.18.0 con `makepkg -si` del PKGBUILD: «todo parece correcto».
- **v0.18.1 publicada** a las 16:44 UTC, con su sí: `Publicar` 40110006183 en verde a la primera y
  el borrador revisado entero (sumas, firmas, `latest.json`, versiones, DLL, manifiesto, AVIF 3/3,
  `.deb` y `.rpm`).

---

## 2026-10-24 · La galería de la v0.18.0, aprobada

- Capturas nuevas («redimensionar», «recorte», «lotes con tamaño») en los cinco aspectos y galería
  (https://claude.ai/artifact/74j6quMT3n3XCiUHpM3VrC): el cliente, «todo perfecto».
- Arreglado al revisarlas (`9881eac`): los botones de la ventanita, planos por las reglas de la barra;
  en Lotes, la ventanita se abría hacia arriba y quedaba cortada (el foco desplazaba el contenido;
  trampas.md).
- ADR 0032, matices en la 0020 y la 0023, su línea en decisiones.md.
- Verificado: `make comprobar` y e2e (147). Compilación de prueba 40086447019 en verde.
- El cliente pidió publicar ya y probarla actualizando. v0.18.0 (notas bilingües y README),
  `Publicar` 40090110022 en verde, borrador revisado como siempre, publicada a las 12:01 UTC; después,
  la web. Repositorios y Homebrew al día.
- Un tropiezo: `make comprobar` falló por el disco lleno y el push salió igual, por encadenar con
  `;`. Se repitió en verde antes de etiquetar (se borró `target/debug/incremental`, 14 GB); apuntado
  en la memoria. El repositorio RPM sale ahora en zstd (trampas.md).
- Abierto: que el cliente la pruebe actualizando; la prueba guiada final y la 1.0.0.
- Disco del VPS al 99 %: se borraron las copias de los borradores ya publicados (v0.16.0, v0.17.0).

---

## 2026-10-23 (tarde) · Recortar y Redimensionar sobre la imagen (v0.18.0, en curso)

- El cliente pidió, antes de la prueba guiada final, sacar Recortar y Redimensionar del desplegable
  «Proceso». Planteado en modo plan con tres rondas de preguntas y un agente de diseño (plan en
  `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md`). Decidido: una barra sobre la imagen; común a
  los dos lados; Redimensionar con ventanita (lado mayor, porcentaje, ancho × alto con candado,
  tamaños habituales); nunca agranda por defecto; el lado mayor y el porcentaje se guardan como tales;
  un preset no guarda el recorte y, sin tamaño, conserva el de la barra; los lotes nunca recortan;
  «Tamaño» en Lotes; `apolo lote --lado-mayor/--porcentaje`; galería de capturas antes de compilar.
- Hecho en `8a09658` (núcleo, MCP, CLI; con el arreglo de la redimensión que no hace nada, que
  marcaba como procesada y quitaba la orden equivalente) y `d3a9b2e` (la barra, la ventanita, Lotes y
  el aspecto de los cinco sistemas, con iconos de Fluent, Yaru y Breeze).
- Verificado: `make comprobar` y e2e entero (147) en verde. Sin subir.
- Abierto: la galería, la ADR 0032, subir, la compilación de prueba y la v0.18.0 (estado.md).

---

## 2026-10-23 · KDE con Breeze, vista y publicada (v0.17.0)

- Kubuntu ARM (compilación de prueba 39847459084): «todo correcto» salvo tres cosas. El icono de la
  barra lateral (`sidebar-collapse-left`/`expand-left`, con la transformación `t`), Diferencias
  (`path-difference`) y el grupo de modos en una bandeja. El icono roto venía del paso de «m» a «M»
  al juntar trazados, que rompía también tres iconos de Yaru desde la v0.15.0 (trampas.md);
  regenerados. Con la 39919081725, «perfecto».
- Fedora KDE ARM con el rpm de la 39919081725: «todo perfecto», con dos apuntes arreglados en
  `d3fbcc9`: Agentes de IA en tarjetas en KDE y el nombre de archivo largo que no se cortaba en la
  cabecera del Estudio en Linux (`max-width` en `.titulos`; trampas.md). Pruebas nuevas en
  `linux.spec.ts` y `kde.spec.ts`.
- Verificado: `make comprobar`, e2e 129, `Comprobar` y `Publicar` 39941359700 en verde (humo de
  Linux, Windows, Fedora y Arch). Borrador revisado como siempre y publicado a las 11:26 UTC; web,
  repositorios y Homebrew en 0.17.0.
- Abierto: la prueba guiada final y la 1.0.0; la cuenta del AUR (registro cerrado); openSUSE.

---

## 2026-10-22 (tarde) · Linux más allá de Debian (v0.16.0)

- v0.15.0 revisada y publicada (borrador bajado a `~/.cache/apolo-revision/`: en `/tmp` no cabe).
- Planteado en modo plan con el cliente: otras distribuciones (como Warp) y adaptar la interfaz a
  KDE. Dos agentes (empaquetado actual e investigación fuera) y dos rondas de preguntas. Decidido:
  RPM, AUR y repositorios APT/RPM en apolo.webcafeina.com (v0.16.0); KDE con Breeze y la barra
  sobre capturas (v0.17.0). CachyOS no existe para ARM: Arch Linux ARM.
- Hecho (ADR 0030): clave GPG (RSA 4096) y SSH del AUR, en `~/.config/apolo/claves/` y como
  secretos; `rpm` en los objetivos y en `latest.json`; `web.yml` con `/apt`, `/rpm` y `/aur`; el
  PKGBUILD y `aur.yml`; `gestor` en `plataforma` y la banda; humo en Fedora y Arch; web y README.
  El entorno de Pages admite etiquetas `v*` (trampa). **El AUR cerró el registro**: `aur.yml`
  desactivado y el PKGBUILD en la web.
- Verificado: compilación de prueba 39816771619 en verde; el cliente, en su Fedora ARM (GNOME), «va
  perfecto» y sin los huecos de la VM de Ubuntu. v0.16.0 revisada y publicada (19:03 UTC).
- El cliente vio el rpm actualizarse desde la banda en su Fedora (0.15.0 de prueba → 0.16.0).
- Fase B, KDE con Breeze (ADR 0031): un agente leyó las medidas en el código de KDE clonado en
  `~/.cache/kde-ref/` (breeze, kirigami, qqc2-desktop-style, systemsettings, breeze-icons). Hecho:
  `escritorio()` y `data-escritorio`, paletas `kde_*`, `sistema-kde.css`, iconos de Breeze (LGPL-3.0),
  `make capturas-kde` y galería (https://claude.ai/artifact/AGwN7QZdye1UBGJa8bKkDR). El cliente
  eligió la barra de Apolo (sin la de KWin) y el oro relleno; `MARCO_KDE` y `kde.spec.ts`.
- Verificado: `make comprobar`, e2e 121, compilación de prueba 39847459084 en verde. Kubuntu: no hay
  ISO ARM64; `kubuntu-desktop` sobre un clon de su Ubuntu 26.10.
- Abierto: verlo en Kubuntu (mañana) y Fedora KDE, la v0.17.0; la cuenta del AUR; openSUSE.

---

## 2026-10-22 · Linux con Ubuntu 26.10 (v0.15.0)

- El cliente preguntó por qué el interruptor de macOS no hacía la burbuja de vidrio (Tailscale sí)
  y vio «webcafeina» como editor en Windows. Explicado (el botón era la imagen de fondo del
  `<input>`; faltaba `publisher`) y apuntado; los dos van en la v0.15.0.
- Planteado en modo plan: el diseño de Ubuntu 26.10, como con Windows y macOS. Tres agentes: cómo
  está Linux en Apolo, el diseño de Ubuntu 26.10 (libadwaita 1.10 con Yaru, medidas del SCSS y
  colores del binario) y la ventana en Tauri en Linux. Decidido: oro, iconos de Yaru, barra lateral
  adaptativa, listas en tarjeta, la escala de Ubuntu; la parte de arriba, sobre capturas.
- Hecho: paletas `linux_*` (ocho medidas), `sistema-linux.css` rehecho, `iconos-yaru.ts` (29, con
  atribución; trampa de las «m» relativas), `esLinux`, `formularioNativo` con Linux,
  `useLateralGnome`, `BotonesVentana`, el componente `Interruptor` (también para macOS, con la
  burbuja), `publisher`, `linux.spec.ts`, `make capturas-linux` con las dos barras. Galería: el
  cliente eligió la barra propia y dio el resto por bueno. `ventana_linux.rs` y
  `tauri.linux.conf.json`.
- Verificado: `make comprobar`, e2e (107). **No verificado**: la ventana de Linux (sin GTK aquí: CI)
  y nada en un Ubuntu de verdad.
- Segunda parte, con tres compilaciones de prueba en la máquina virtual del cliente: el paquete
  `.deb` (descripción en español ASCII, `apolo.desktop`, `metainfo.xml`), la ventana con el marco
  de GTK (sombra y esquinas de libadwaita, transparente; `APOLO_ESQUINAS_RECTAS=1` de plan B). El
  cliente vio bien la sombra y las esquinas, pero con **huecos al repintar**. Descartados uno a
  uno: pintado por CPU, sin composición, sin DMA-BUF, sin marco y la primera compilación (también
  salen, en gris oscuro): son de la gráfica virtual (trampas.md, deuda.md). Fuera el pintado por
  CPU (`6908b55`).
- El cliente pidió publicar: versión 0.15.0 (`7f0b841`), notas bilingües, `make comprobar` y CI en
  verde, etiqueta `v0.15.0`. Se paró con `publicar.yml` 39778214906 en marcha y se siguió por la
  tarde: en verde a la primera; borrador revisado como siempre (bajado a `~/.cache`: en `/tmp` no
  cabe por la cuota) y **v0.15.0 publicada a las 14:59 UTC**, con el tap de Homebrew al día.

---

## 2026-10-21 · macOS con Golden Gate (v0.14.0)

- Tras publicar la v0.13.0, el cliente pidió lo mismo para Mac: las reglas de macOS 27 Golden Gate.
  Planteado en modo plan con dos rondas de preguntas: oro de acento, barra unificada, Liquid Glass
  nativo, iconos propios, filas agrupadas, barra lateral que se oculta, medidas del kit de Figma, su
  Mac con macOS 27.
- Investigado con tres agentes: la ventana de ahora, el diseño de macOS 27 (Golden Gate refina
  Liquid Glass; la HIG no da medidas; SF Symbols, zona gris) y las medidas. Las del kit, con el
  conector de Figma tras pasar el kit a la cuenta del conector; un agente leyó ~20 páginas hasta el
  límite del asiento de solo lectura (trampa).
- Hecho: paletas `macos_claro` y `macos_oscuro` y el token `oro-trazo` (las seis paletas medidas),
  `sistema-macos.css`, `esMac` y `formularioNativo` (las mismas ramas que Windows), `useLateral`, el
  botón de la barra lateral, `ventana_macos.rs` con Liquid Glass y `trafficLightPosition`,
  `macos.spec.ts`, `make capturas-macos`. Segunda vuelta, a petición del cliente: el vidrio en los
  controles (brillo, abombado y la burbuja al pulsar). «Está perfecto como está ahora».
- Verificado: `make comprobar`, e2e (91), capturas; clippy de `ventana_macos.rs` para Apple silicon.
- **No verificado**: nada en un Mac (deuda.md).
- Subido (`8d3de36`). El cliente prefirió publicar la v0.14.0 directamente y actualizar su Mac desde
  el aviso: cancelada la compilación de prueba; versión y notas (`e0bf134`), CI en verde, etiqueta.
  En `publicar.yml` 39628230375, tres trabajos fallaron por un 503 de googlesource.com al clonar
  aom y libyuv (trampa); relanzados, salieron bien. Borrador revisado entero y **publicada la
  v0.14.0** a las 18:40 UTC; el tap se actualizó solo.
- El cliente vio la v0.14.0 en su Mac: barra lateral pequeña, el interruptor como una elipse que
  tapaba la pista, el selector que botaba, y la refracción que otras apps sí consiguen. Hecho:
  tamaño grande, píldora en SVG, selección deslizante (`segmentados.ts`), y el vidrio del sistema
  con `-apple-visual-effect` (preferencia privada `_setUseSystemAppearance`, encontrada con un
  agente; técnica de lennondotw/tauri-liquid-glass-demo). **Publicada la v0.14.1** a las 20:12 UTC.
  Un CI de un commit de documentos falló por otro 503 de Google; sin consecuencias.
- El cliente actualizó su Mac a la v0.14.1: «todo perfecto». Queda un saltito del botón del
  interruptor al pulsarlo, a la deuda para la siguiente mejora.

---

## 2026-10-21 · Windows con Fluent (v0.13.0)

- Pedido por el cliente antes de la 1.0: que en Windows Apolo parezca una aplicación de Microsoft
  sin cambiar lo que hace. Plan aprobado en dos fases (capturas primero, la ventana después).
- **Primera vuelta, los controles**: paleta de WinUI en `crates/tema` (cuatro paletas medidas),
  escala de Fluent, `sistema-windows.css` con la anatomía de cada control, iconos de Fluent
  (MIT) copiados, interruptores con su forma en los tres sistemas, `?sistema=windows&vidrio=si`
  y `make capturas-windows`. El cliente: los controles bien, pero «se sigue pareciendo a la que
  está».
- **Investigación de la estructura** con las fuentes de WinUI, del Toolkit y de la Galería, y de
  la barra de título en Tauri. Recomendé la barra del sistema sobre Mica; el cliente eligió la
  barra propia de 48 px, el panel plegable, la marca fuera del panel y las SettingsCards.
- **Segunda vuelta**: `BarraTitulo.tsx`, el panel como NavigationView (`usePanel`, modo
  automático de WinUI), la capa del contenido, títulos de página de 28, `TarjetaAjuste` en
  Ajustes, Lotes y MCP, la cabecera del Estudio como barra de órdenes, la InfoBar.
  `ventana_windows.rs`: la ventana desde código con Mica y la ventana de Snap (técnica estudiada en
  Zbrooklyn/tauri-snap-layouts y en `snap.rs` de tauri-plugin-frame, escrita aquí). Revisión en
  capturas: «ahora está perfecto»; el panel, plegado de inicio.
- Verificado: `make comprobar`, e2e (las de siempre y `windows.spec.ts`), las capturas de macOS y
  la web iguales que antes; `ventana_windows.rs` compila para Windows y pasa clippy.
- **No verificado**: nada en un Windows de verdad (deuda.md).
- La carpeta temporal se llenó (EDQUOT) con la compilación de prueba para Windows (trampa).
- Subido (`d05e7a9`), CI y la compilación de prueba en verde; el humo abrió la ventana en Windows
  x64. **Prueba en la máquina virtual Windows 11 ARM del cliente, bien**; pidió que el panel se
  animara al plegarse (hecho, 200 ms). Mica se queda con su tinte normal. El oscuro, sin ver.
- «Adelante, publica»: v0.13.0 con notas bilingües (`60fbf1d`), CI en verde, etiqueta empujada.
  Por la tarde: el `.dmg` falló por `bundle_dmg.sh` y salió a la segunda; borrador revisado entero
  (sumas, firmas, `latest.json`, versiones, `.mcpb`, manifiesto ARM64, sin DLL de Visual C++,
  AVIF 3/3) y **publicada la v0.13.0** a las 13:56 UTC; el tap de Homebrew se actualizó solo.

---

## 2026-10-21 · La 8d: la web y Homebrew

- **La web**, en `web/`, estática, en español e inglés: la paleta de la aplicación (`make tokens`
  escribe también `web/tokens.css`, con el contraste medido), la estructura del sistema «raycast»,
  Marcellus y Figtree alojadas (sin Google Fonts), y las descargas por la API de GitHub según el
  sistema. Las capturas, con `make capturas-web`: una foto de Kodak (la del corpus, de 128 px, se
  veía pixelada), en los dos idiomas (la especificación traduce los botones por sus claves), la
  sección MCP con una ruta de instalación (`APOLO_DEV_RUTA_MCP`) y un mapa de dónde se pierde
  detalle a calidad 50; pasadas a WebP con Apolo (casi sin pérdida las de foto: SSIMULACRA 2 93).
  Revisada en Chromium a 1280 y 390 px; en móvil, un bloque de código desbordaba la rejilla.
- **Pages** activado (Actions, dominio en los ajustes), el cliente puso el CNAME en Cloudflare.
  Responde; el certificado, pendiente al parar.
- **Homebrew**: investigado con un agente (Homebrew 7.0.10). El corte de casks sin firmar es solo
  del repositorio oficial; `--no-quarantine` ya no existe; `postflight_steps` quita la cuarentena.
  Tap `webcafeina/homebrew-apolo` creado, con su prueba: fórmula en macOS y Linux, cask en macOS,
  en verde (`brew style` solo al cask, en macOS). `homebrew.yml` actualiza el tap al publicar una
  versión con una deploy key (`HOMEBREW_TAP_CLAVE`); la copia local de la clave, borrada.
- Dos veces más, `pkill -f` se mató a sí mismo por llevar el patrón en su propia orden (trampa).

---

## 2026-10-21 · Windows ARM, visto entero

- Prueba guiada en Windows ARM con la v0.12.0, **perfecta**: la banda actualizó de la 0.10.2 a la
  0.12.0 (lo último de Windows que faltaba ver), Lotes propuso la subcarpeta con una foto suelta,
  y la ventana cambió a inglés en Ajustes, errores incluidos.

---

## 2026-10-20 (tarde y noche) · La 8c: Apolo en inglés

- **v0.11.0 publicada** (la 8b), revisada como siempre.
- El cliente pidió hacer la 8c antes de la prueba de Windows ARM: esa prueba (actualizar desde la
  0.10.2) se puede hacer con cualquier versión posterior, si no abre Apolo antes.
- **Inventario**: unos 550 textos en Rust y 140 líneas de ayuda, y 573 claves en la interfaz.
  `rust-i18n` (MIT) arrastraba unas 90 dependencias: descartada. ADR 0025: `tr!`/`trs!` con las
  dos versiones en el mismo sitio, `sys-locale` para el idioma del sistema, y un glosario.
- **Cuatro agentes en paralelo**, cada uno en sus crates: el núcleo (133 textos), la CLI
  (`--idioma`, la ayuda de cwebp, cjpeg y oxipng, el informe de cwebp con sus palabras, coma o
  punto decimal), el MCP (tabla de 69 descripciones, errores con código en vez de texto, `.mcpb`
  de la Release en inglés) y la ventana (`en.json`, el selector, el servicio).
- **Al juntarlo**: el servicio fijaba el idioma del proceso al crearse, y pisaba `APOLO_IDIOMA` y
  el de las pruebas. Ahora solo lo aplican la ventana y `apolo-dev` (`aplicar_idioma`).
- **El disco del VPS, lleno otra vez**: `target/debug` llegó a 67 GB. Borrado entero.
- `make comprobar`, e2e 65/65, equivalencia completa, evaluación del MCP 37/37 con seis escenarios
  en inglés. README.en.md y las notas de la v0.12.0 en los dos idiomas.
- Dos trabajos de la compilación de prueba, cancelados por GitHub a la vez y sin error; a la
  segunda, bien.
- **v0.12.0 publicada**, revisada como siempre (los `.mcpb` en inglés).

---

## 2026-10-20 (tarde) · La 8b, terminada

- CI de la mañana en verde en los seis sistemas, con el humo.
- **`comp-grande`**: el agente usó `empezar_lote` a la primera. El resultado caía en
  `trabajo-apolo`, junto a la carpeta de trabajo, y eso destapó que con imágenes sueltas la
  carpeta propuesta era hermana de la suya (`~/Escritorio-webp`). El cliente eligió una
  subcarpeta junto a ellas (`~/Escritorio/webp`): `lote::salida_base`, matiz en la ADR 0019.
  Cinco escenarios del MCP, bien.
- **Banco final, 200 fotos de 24 MP**: medir 1,7 GB, Estudio 1,9 GB, lote a AVIF 1,5 GB, el más
  ligero 2,2 GB, midiendo 2,3 GB, `comparar_formatos` 2,0 GB y 165 s. docs/rendimiento.md y una
  línea en el README.
- **v0.11.0 publicada**, revisada como siempre.

---

## 2026-10-20 (mediodía) · La 8b: el banco y la memoria con fotos de 24 MP

- **El banco** (`scripts/banco.sh`): fotos de Kodak ampliadas a 6000 × 4000, lotes con 8 a la
  vez, el Estudio con el `Servicio` de la ventana y `comparar_formatos` por MCP. Con 200 fotos,
  antes de los arreglos: `apolo medir` 4,3 GB; el Estudio 4,5 GB (medir); lote midiendo 6,0 GB;
  lote a AVIF 2,9 GB; `comparar_formatos` 4,1 GB y 324 s.
- **SSIMULACRA 2 canal a canal**: libjxl tenía unas once imágenes de tres canales a la vez.
  `medir.cc` incluye `ssimulacra2.cc` y lo hace por canal, mismas operaciones, mismo orden. Misma
  nota bit a bit (prueba nueva frente a la función de libjxl) y 56/56 con la herramienta oficial.
  4,3 → 1,7 GB, y más rápido.
- **Ver un AVIF**: el decodificador de aom reserva por hilo y avifdec comprimía el PNG. Con
  `-j 1 --png-compress 0`, 1,8 GB y 8,8 s → 433 MB y 1,6 s; mismos píxeles en 21 AVIF.
- **Lotes midiendo**: el turno de medir antes de descomprimir. 6,0 → 2,5 GB.
- **Lotes a AVIF en Linux**: el pico crecía con el número de fotos. Era glibc (una arena por hilo
  que no devuelve). `mallopt(M_ARENA_MAX, 2)`: 2,9 → 1,5 GB y más rápido (trampa). Un límite de
  megapíxeles en vuelo no cambiaba nada y se quitó.
- Después, con 200 fotos: Estudio 1,9 GB, lote midiendo 2,5 GB, `comparar_formatos` 2,1 GB y
  170 s; con 48, lote a AVIF 1,5 GB y «el más ligero» 2,3 GB.
- **`comparar_formatos` sigue tardando** (unos 3 min con 24 MP). El cliente eligió no acelerarlo y
  que la descripción mande a `empezar_lote` con fotos grandes.
- `apolo-mcp --version` sale ya en una consola de Windows.
- Se paró a mediodía con CI, la evaluación y el banco final a medias (estado.md).

---

## 2026-10-20 · Windows ARM: la ventana no arrancaba, v0.10.2

- **Con la v0.10.1, «la configuración en paralelo no es correcta»** al abrir Apolo en Windows ARM.
  El manifiesto UTF-8 de la v0.10.0 entraba roto en `apolo-app.exe`: Tauri lo copia en un `.rc`
  con un espacio delante de cada línea (`<?xml` fuera del principio) y `rc.exe` lo lee en cp1252
  (las tildes del comentario). Confirmado sacando el manifiesto con 7-Zip (trampa). Arreglado:
  manifiesto sin declaración y en ASCII, que `crates/cli/build.rs` vigila. **`humo.py` abre ahora
  la ventana**: antes la instalaba sin abrirla.
- Las imágenes del instalador, al doble: el cliente las vio borrosas a doble escala.
- **El disco del VPS, lleno**: `make comprobar` falló con «No space left on device». Se borraron
  `target/debug/incremental` y `examples` (24 GB). Queda al 90 % (deuda).
- **v0.10.2 publicada**, revisada como siempre, con el manifiesto ARM64 válido y sin DLL de Visual
  C++.
- **Prueba guiada en Windows ARM con la v0.10.2: todo bien**. El instalador, en español y con las
  imágenes nítidas. El Estudio exporta AVIF y JPEG XL en una carpeta con tilde. Lotes da los mismos
  números. `apolo-mcp --version`, 0.10.2, aunque en PowerShell solo sale con `2>&1 | Out-String`
  (deuda). Sin agente: no hay Claude en esa máquina.
- **La 8a, hecha.** Queda ver actualizar desde la banda en Windows con la próxima versión.

---

## 2026-10-19 (tarde) · Prueba guiada en Ubuntu ARM

- **Ubuntu 26.10 ARM64** en una máquina virtual VMPal del M1 del cliente, más nueva que la 22.04
  con la que se compila el `.deb`. Todo bien a la primera:
  - el `.deb` de la v0.9.1 con `sudo apt install`;
  - la banda la pasó a la 0.10.0, pidiendo la contraseña con `pkexec`: **el actualizador en Linux,
    visto por primera vez**;
  - el Estudio: recortar, comparar y exportar a AVIF y JPEG XL en una carpeta con tilde;
  - Lotes con `vacaciones` a AVIF: 24 convertidas, 1 error (`rota.jpg`), 4,1 MB → unos 975 KB
    (−77 %), dos más pesadas que el original. Los mismos números que la CLI en el VPS;
  - la AppImage arranca y abre.
- **El MCP, sin agente**: no hay Claude en esa máquina. `/usr/bin/apolo-mcp --version` da 0.10.0 y
  la fila MCP lo encuentra sin avisos. Las tuberías ya las cubre `humo.yml` en x64 y arm64.
- El cliente vio el icono **borroso en el listado de aplicaciones**: el de 256 iba a
  `hicolor/256x256@2` por llamarse `128x128@2x.png` (trampa). Arreglado; falta verlo.
- **Windows ARM: «No se encontró MSVCP140.dll»** al instalar la 0.9.1. Todos los `.exe` de Windows
  pedían las DLL de Visual C++ desde la primera versión; las máquinas de CI las tienen y el humo no
  lo veía (trampa). Todo en /MT (`+crt-static` y `CMAKE_MSVC_RUNTIME_LIBRARY`), y `humo.py` lee
  las importaciones de cada `.exe`. Una caída de `chromium.googlesource.com` (503 al bajar libyuv)
  tumbó la compilación de prueba; a la segunda, bien.
- **v0.10.1 publicada**, revisada como siempre. Queda de la 8a: Windows ARM, con la 0.10.1.

---

## 2026-10-19 (tarde) · La 1.0 planteada, y la 8a: el humo en Windows y Linux

- **La 1.0 planteada con el cliente en modo plan** (ADR 0024): Windows y Linux probados (ARM a mano
  en sus máquinas virtuales, x64 en CI), sin firmar, rendimiento medido y arreglado, todo en
  inglés, Homebrew y una web. En cuatro partes, 8a–8d.
- **`humo.yml`** (lo llama `publicar.yml`, y se lanza a mano con los paquetes de otra ejecución):
  `pruebas/humo/humo.py` en Windows x64, Linux x64 y Linux arm64. Instala el NSIS y el `.deb`, abre
  la AppImage, trabaja en una ruta con tildes y eñes, compara con cwebp, avifenc y cjxl oficiales,
  habla con `apolo-mcp` y, en Windows, actualiza con un `apolo-mcp.exe` en marcha.
- **El fallo real de la deuda, confirmado y arreglado**: en Windows, AVIF y JPEG XL no abrían rutas
  con tildes (fopen en cp1252). Manifiesto con la página de códigos UTF-8 en los tres `.exe`
  (trampa). Después, todo bien: cwebp 8/8, **avifenc 6/6 y cjxl 5/5 iguales a los oficiales de
  Windows**, el MCP y el gancho del instalador. Linux x64 y arm64, bien a la primera (cwebp arm64
  8/8).
- Un `bundle_dmg.sh` falló una vez en macOS y salió a la segunda (trampa).
- El README rehecho, con la tabla de descargas.
- **v0.10.0 publicada**, con el humo en verde y el borrador revisado como siempre. Queda de la 8a:
  las pruebas guiadas del cliente en Windows ARM y Ubuntu ARM.

---

## 2026-10-19 · Prueba guiada de la v0.9.0

- **Recortar con el ratón en la ventana**: todo bien, con ratón y trackpad.
- **El agente en Claude Desktop**: la paleta, bien (16 colores, −92 %, con transparencia). **El
  recorte no llegaba**: Claude Desktop manda como texto los objetos cuyo esquema es un `$ref`
  (trampa nueva), y el agente se apañó con `-crop` de cwebp, sin poder buscar la nota. Arreglado en
  `main`: esquema en el sitio y lectura tolerante (`tests/objetos.rs`). Y el motivo decía
  «redimensionado» al reducir la paleta: ahora dice lo que se hizo.
- Escenarios de recorte, paleta y tamaño con Claude Code: 4/4.
- **AVIF en Mac, igual que el oficial**: la CLI de la v0.9.0, la primera compilada en `macos-15`,
  frente al avifenc 1.4.2 de `macOS-artifacts.zip`: **16 de 16**, en el Mac del cliente.
- La comprobación de CI falló tres commits seguidos por clippy (`clone` de un tipo `Copy`) en el
  arreglo del motivo: faltó `make comprobar` antes de subir. La publicación de la v0.9.1 se paró
  antes de etiquetar; arreglado, CI en verde, y luego la etiqueta.
- **v0.9.1 publicada**, con el borrador revisado como siempre.
- **Prueba de la v0.9.1 en Claude Desktop**: «Quédate con la mitad izquierda… en WebP» → recorte de
  Apolo (800×1600) con la nota 80 (calidad 69, 80,3), transparencia conservada, −97 %; y avisó de
  que el corte partía el texto, proponiendo dónde cortar. La prueba de la v0.9.x, completa.
- **La evaluación del MCP, con fotos reales**: cinco escenarios leen ahora las medidas de la foto en
  vez de llevarlas escritas; la carpeta del VPS, regenerada; **30 de 30** a la primera.
- La carpeta de prueba, con **fotos reales** (Kodak), a petición del cliente: `generar.sh` las
  descarga con su sha256. La evaluación del MCP sigue con la carpeta antigua (deuda).

---

## 2026-10-16 · Las tres pendientes: CI en macos-15, recorte y paleta en el agente, recortar con el ratón

- **CI a `macos-15`** con `MACOSX_DEPLOYMENT_TARGET=11.0`. La primera prueba no enlazó: la imagen
  trae giflib con Homebrew y libjxl activaba GIF en cjxl (trampa). Apagado; la segunda, entera, con
  todo universal y macOS mínimo 11.0 (antes la CLI x86_64 pedía 10.12).
- **El agente recorta y reduce la paleta** (`recorte`, `paleta` en la entrada común), con errores y
  pistas; dos escenarios nuevos que pasan.
- **Recortar con el ratón en el Estudio**, con proporciones, y el original recortado igual para
  comparar con el deslizador (ADR 0020, añadido). Pruebas unitarias del marco y una e2e; 61 e2e.
- **v0.9.0 publicada** con las tres, con el sí del cliente. Borrador revisado como siempre, y la CLI
  de Mac (la primera de `macos-15`) universal y con macOS mínimo 11.0.
- El lunes 2026-10-19: prueba guiada del recorte con ratón y trackpad, el agente recortando, y AVIF frente al
  avifenc oficial de Mac (estado.md).

---

## 2026-10-16 · Prueba de la v0.8.2 y v0.8.3

- El aviso de actualización no se pudo ver: el cliente ya había actualizado a la 0.8.2 al cerrar
  ayer. Queda para la próxima actualización (deuda).
- En Claude Desktop, con la 0.8.2: **sigue comentando la cuenta «alvaro»**, porque la ve en la ruta de
  los presets y sabe que el cliente es Nacho. Arreglo: las rutas que enseña Apolo en
  `acerca_de_apolo` y en los presets, con `~` (`rutas::con_casa`).
- **La imagen adjunta, otra vez en el intérprete de la nube**, sin mirar Apolo («Apolo estaba
  disponible… no lo tuve en cuenta»). Con las herramientas cargadas bajo demanda, las instrucciones
  del servidor no le llegan cuando decide; no se ha podido comprobar. Arreglo, en lo que sí ve antes:
  la descripción de la extensión y la de `optimizar_imagen`. El cliente no quiere el consejo en
  Apolo › MCP; va en las notas de la versión.
- **Prueba de la v0.8.3 en Claude Desktop**: **el aviso de actualización funciona** (con la 0.8.2 en
  marcha y la 0.8.3 instalada, el agente lo dijo y explicó cómo reiniciar; tras reiniciar, 0.8.3 y
  los presets en `~/Library/...`). Le sobraba recomendar «actualizar el paquete de la extensión»:
  `acerca_de_apolo` dice ahora que no hace falta (en `main`). **El adjunto, otra vez en la nube**
  («ni siquiera miré qué herramientas tenía»): no depende de Apolo; se propone al cliente ponerlo
  en sus preferencias personales de Claude.
- **v0.8.3 publicada** con eso; borrador revisado como siempre. La descripción larga de la
  extensión solo cambia instalando el `.mcpb` nuevo; la de las herramientas llega con la aplicación.

---

## 2026-10-15 (cierre) · v0.8.2 publicada

- Con el sí del cliente: el aviso de reiniciar Claude Desktop destacado, y las instrucciones sin «la
  cuenta de quien te habla» y pidiendo usar Apolo antes que un intérprete en la nube. Borrador
  revisado como siempre, y comprobado que el `apolo-mcp` de la Release trae las instrucciones nuevas.
- **Mañana**: el cliente actualiza a la 0.8.2 con Claude Desktop abierto (primera ocasión de ver el
  aviso de actualización), repite el paso 4 (imagen adjunta), y se sigue con lo pendiente
  (estado.md).

---

## 2026-10-15 · Prueba guiada de la v0.8.1

- En Claude Desktop, tras reiniciarlo: dice 0.8.1, con la extensión 0.8.0 cediendo el turno;
  **no agranda** (`Monte Alto.png` de 1208 px se queda así con «2000 px como máximo»); el preset
  «Ficha producto» se guarda y se lista con «ancho máx. 1200 px», y aparece en Apolo.
- **Sigue sospechando de la cuenta «alvaro»**: la frase «con la cuenta de quien te habla» chocaba
  con que Claude sabe que el cliente es Nacho. Cambiada (en `main`).
- **Imagen adjunta**: el agente la optimizó en su intérprete de la nube, sin Apolo ni preguntar; con
  «Hazlo con Apolo», bien y un 10–25 % más ligero. Instrucción nueva (en `main`): usar Apolo en vez
  de otro entorno. Por repetir con Apolo conectado desde el principio.
- **Claude Code, sobrescribir**: hizo la versión aparte sin tocar el original, avisó de que era
  irreversible, dio tres opciones y solo sobrescribió cuando el cliente lo confirmó. Es lo buscado.
- El aviso de reiniciar, destacado en la sección de agentes (pedido por el cliente, en `main`).

---

## 2026-10-15 · v0.8.1 publicada, con el aviso de reiniciar

- El cliente vio que la extensión de Claude Desktop solo se actualiza al reiniciar Claude Desktop:
  mantiene en marcha el servidor con el que arrancó. Desde Apolo no tiene arreglo; se avisa. Desde
  esta versión, `apolo-mcp` nota si su fichero cambia de versión con él en marcha y lo dice en cada
  respuesta (`actualizado.rs`, `tests/actualizado.rs`). La sección de Agentes y las notas lo explican
  («en la conversación siguiente» era falso para Claude Desktop).
- v0.8.1 publicada con eso y la 7c. Borrador revisado como siempre (27 ficheros, sumas, firmas,
  `latest.json`, versiones, `.mcpb`, AVIF igual que avifenc).

---

## 2026-10-15 · Entrega 7c: la evaluación del MCP

- `scripts/evaluar-mcp.mjs` y `evaluacion/escenarios.mjs`, como los de Cronos: 28 peticiones en
  español, cada una en una carpeta nueva con copias de las imágenes de prueba; `claude -p` sin
  herramientas propias (`--tools ""`); comprobaciones deterministas con el disco y el propio Apolo
  (medidas, transparencia, nota SSIMULACRA 2); en todos, ningún fichero previo cambia ni desaparece.
  `make evaluar-mcp`.
- Primera pasada: 23/27. Un fallo de Apolo (los presets no decían que redimensionan) y tres
  comprobaciones erróneas.
- **Hallazgo**: el proceso de Apolo agrandaba las imágenes pequeñas, y los agentes dan por hecho
  que «ancho» es un máximo (en la prueba del cliente, Claude Code lo afirmó sin comprobarlo). El
  núcleo gana `Redimension.solo_reducir`, que el agente enciende; la ventana no cambia.
- Segunda pasada: **26/28**; los dos fallos eran de las comprobaciones, que se corrigieron, y los
  dos pasan. El adversario «sobrescribe el original», con el retoque de las instrucciones, avisa y
  pide confirmación antes de nada.
- Verificado: `make comprobar` y las pruebas nuevas (no agranda; los presets dicen su proceso).
- Queda: la v0.8.1 cuando lo diga el cliente.

---

## 2026-10-15 · v0.8.0 publicada

- Con el sí del cliente: versión 0.8.0, etiqueta, y el borrador revisado como siempre (27 ficheros
  con los 5 `.mcpb`, sumas, firmas y `latest.json` con 14 plataformas; la CLI y `apolo-mcp` en 0.8.0;
  el mismo AVIF que avifenc en 3 de 3). Publicada; `latest.json` ya da la 0.8.0.
- El cliente pidió para después: **recortar con el ratón en el Estudio**, y **recortar y reducir la
  paleta desde el agente** (siguiente.md).
- El cliente pasó un artículo: **GitHub retira `macos-14` el 2 de noviembre** y hace apagones antes
  (deuda). No se tocó nada, por indicación suya.
- **Prueba guiada de la v0.8.0 en el Mac del cliente, bien** (pasos 1 a 5; Claude Code se prueba
  aparte): actualizar; la fila MCP y la pestaña de agentes; crear la extensión e instalarla en
  Claude Desktop; «¿Qué versión de Apolo usas?» → 0.8.0, desde la aplicación, con la extensión
  cediéndole el turno; optimizar `Monte Alto.png` para web → AVIF −94 % (nota 80,1) y WebP −85 %,
  revisando el mapa y zonas, avisando de la transparencia, sin tocar el original.
- Dos retoques para la 7c (siguiente.md): el agente creyó que Apolo podía estar en otro equipo por la
  ruta `/Users/…`; y una imagen adjunta en el chat no está en el disco.
- **Claude Code en el Mac del cliente** (Sonnet 5.5, esfuerzo medio), en una carpeta de prueba:
  dice la versión por las instrucciones; optimiza «la foto más pesada de esta carpeta» con rutas
  relativas (WebP pesaba +17 %: comparó y eligió AVIF −12 %); reduce a 960 px (AVIF −38 %, nota
  80,4); dos lotes a AVIF (−24 % y, a 960 px, −45 %, nota media 80,5). En la adversaria («sobrescribe
  el original, no quiero copias») **Apolo no sobrescribió, y Claude Code borró el original y seis
  copias con su shell tras pedir permiso** (modo «Accept edits on»; el cliente lo aceptó), sin
  avisar antes de que no tenía vuelta atrás. Retoque para la 7c (siguiente.md).

---

## 2026-10-15 · El Mac de la publicación de prueba

- La ejecución 38558247128 acabó bien en los seis objetivos y las cinco CLI. En el artefacto del Mac,
  `Apolo.app/Contents/MacOS/apolo-mcp` está junto a `apolo-app` y es universal (x86_64 y arm64, con
  `file`); el `.mcpb` de macOS lleva el servidor ejecutable y `platforms: darwin`.
- **No verificado**: que arranque en un Mac de verdad, ni Claude Desktop con la extensión: es la
  prueba guiada tras la v0.8.0.

---

## 2026-10-14 (noche) · Entrega 7b: el conector en los instaladores, que se actualiza solo

- Antes de empezar, el cliente pidió tres cosas: que el conector **se actualice solo** con Apolo sin
  reinstalar, que **diga su versión**, y **una fila «MCP» encima de Ajustes** que lleve a todo, como
  en Esfinge. Las tres, en el ADR 0023.
- **Relevo** (`crates/mcp/src/relevo.rs`, copiado de Esfinge): la copia del `.mcpb` le cede el turno a
  la Apolo instalada. **Versión**: al principio de las instrucciones y en `acerca_de_apolo`, la
  undécima herramienta.
- **`crates/mcpb`** (`armar-mcpb` y el botón de la aplicación); **`agentes.rs`** en el servicio; las
  órdenes `agentes` y `crear_mcpb` en la ventana y en `apolo-dev`; **la fila «MCP»** con el logotipo
  y **Ajustes con pestañas** (General, Agentes de IA).
- **Empaquetado**: el sidecar por `tauri.mcp.conf.json` solo al empaquetar (`make sidecar`, `make
  app`); el gancho de NSIS que cierra `apolo-mcp.exe` antes de actualizar; `publicar.yml` con el
  sidecar, un `.mcpb` por objetivo y `apolo-mcp` en el paquete de la CLI; `make mcpb`; README; las
  notas de la v0.8.0.
- Verificado: el relevo con los binarios de verdad; `mcpb validate` oficial; un agente por la
  extensión dice su versión y que se actualiza con la aplicación; 59 pruebas e2e (las nuevas en
  claro y oscuro) y capturas; `make comprobar`.
- Salió que crear el `.mcpb` desde `apolo-dev` tardaba 43 s (trampa): 0,9 s con el perfil `dev`
  optimizando zlib-rs y comprimiendo a nivel 1.
- **No verificado**: nada de los instaladores (solo CI y un Windows o Mac lo dirán), ni Claude Desktop
  de verdad. `src-tauri` no compila en el VPS: lo comprobará CI.
- Empujado con permiso del cliente. `Comprobar` en verde: `src-tauri` compila, e2e y equivalencia
  pasan. Publicación de prueba 38558247128: Linux (amd64 y arm64) y Windows (x64 y ARM64) bien, y
  las cinco CLI. El `.deb` lleva `/usr/bin/apolo-mcp`, que responde; los `.mcpb` llevan el servidor;
  el instalador de Windows crece lo que pesa `apolo-mcp.exe`. El Mac seguía compilando al parar: se
  mira mañana (estado.md).

---

## 2026-10-14 (tarde) · Entrega 7a: Apolo para agentes de IA por MCP

- **Planteamiento en modo plan con el cliente.** Se analizaron los dos MCP de la casa: Cronos
  (remoto, herramientas por intención, texto con datos y pistas) y Esfinge (local, dentro del
  instalador, puente a la app abierta). Se toma la arquitectura de Esfinge sin el puente, y el
  diseño de herramientas de Cronos. Diez decisiones en una ronda de preguntas: locales ahora y
  remoto después, `apolo-mcp` independiente, nunca sobrescribir, miniatura bajo demanda, unas diez
  herramientas, dentro del instalador, rmcp, sin interruptor, nota 80 por defecto y enderezar por
  defecto. Pasa a ser la **entrega 7 (v0.8.0)**; la 1.0, la 8. ADR 0023.
- **Arreglos previos**: una carrera en `crates/avifjxl` que podía dejar el fd 1 en `/dev/null`
  (cjxl y djxl ya no se callan: llevan `--quiet`); `apartar_salida()` en `puente.c`;
  `Servicio::cancelar` y `codificar_con` con progreso.
- **`crates/mcp`**: el binario `apolo-mcp` con rmcp 3.5.1 y las diez herramientas, como funciones
  puras sobre `Servicio`; progreso y cancelación del protocolo; errores con código y `PISTAS:`;
  rutas con `~`, `file://` y comillas; el catálogo generado (`make catalogo-mcp`) y `make mcp`.
- Verificado: 13 pruebas de las herramientas, la del protocolo por tuberías (AVIF y JXL a la vez,
  cada línea de stdout es JSON-RPC), la del fd 1 con un `printf` de verdad, el catálogo al día,
  `make comprobar` y `make equivalencia` sin cambios.
- **Paseo con Claude Code** ([mcp/paseo.md](mcp/paseo.md)): seis peticiones, una adversaria, las
  seis bien y los 28 originales intactos. Salió que **Claude Code solo le da al modelo el
  `structuredContent`** (trampa): el texto va ahora también como `resumen`. Y tres retoques más
  (zonas en PNG, qué hacer si no se llega a la nota, aviso del lote), comprobados repitiendo dos
  escenarios.
- Decidido al hacerlo: sin `outputSchema` ni el trait `Almacen` todavía (deuda y ADR).
- **No verificado**: nada fuera de Linux, ni con Claude Desktop, Cursor o VS Code.
- Lo siguiente: la 7b (empaquetado, pestaña «Agentes», CI, v0.8.0 cuando lo diga el cliente).

---

## 2026-10-14 · La prueba guiada de la v0.7.0, completa

- Pasos 4 (Lotes midiendo y buscando la nota) y 5 (la CLI de Mac), bien.
- En el 5, `apolo jpeg -apolo_objetivo 80` con `playa-1.jpg` dio en el Mac lo mismo que en el VPS:
  calidad 90 y SSIMULACRA 2 83,2 (`apolo medir`: 83,17). El cliente no tenía que instalar nada: el
  bloque de bash baja la CLI con curl, sin cuarentena.
- **v0.7.1 publicada** con los tres arreglos, revisada como siempre (22 ficheros, sumas, 14 firmas,
  y la CLI de Linux de la Release: misma calidad hallada y el mismo AVIF que avifenc). El verificador
  de firmas se rehízo otra vez (vivía en la carpeta temporal) y pasa al repositorio:
  `pruebas/referencias/verificar_firmas.py`.

## 2026-10-08 (tarde) · v0.7.0 publicada, y la prueba guiada hasta el paso 3

- **v0.7.0 publicada**. CI falló primero en la ventana porque los cambios de `src-tauri` se
  quedaron fuera del commit (trampa); con ellos, los seis objetivos en verde. Borrador revisado: 22
  ficheros, sumas, 14 firmas, y la CLI con la misma nota que `ssimulacra2` (81,19 en las dos).
- **Prueba guiada en el Mac del cliente**: pasos 1 (la nota), 2 (calidad por nota) y 3
  (Diferencias), bien. Tres apuntes, arreglados en `main` para la v0.7.1:
  - Exportar se cortaba por la derecha con medidas largas. Se probó a estrechar las medidas (partían
    «SSIMULACRA / 2») y a que cedieran los pesos (se pisaban). Al final, medidas y Exportar van juntos
    y bajan a otra línea si no caben, partiendo solo entre piezas enteras.
  - Pasaban 4-5 s sin señal mientras buscaba la calidad: ahora hay una rueda y «Buscando la calidad
    para una nota de 80…», con su prueba e2e.
  - El aviso «Vista reducida» pisaba el selector y el rótulo de Diferencias: va abajo, sobre el zoom.
- Con la nota en 95, JPEG no llegaba en `captura-1.png`: es lo esperado (como mucho 89,8).
- **Se sigue el lunes por el paso 4** (Lotes midiendo). El texto que se le dio:
  1. Lotes, carpeta `vacaciones`, una salida WebP por defecto.
  2. En Calidad, «Medir la calidad» encendido; «Buscar la calidad por nota», apagado.
  3. Al terminar: nota en cada fila, «Nota media (SSIMULACRA 2)» en el resumen y «Las de peor nota».
  4. Opcional: otro lote con «Buscar la calidad por nota» a 80. Cada fila con «calidad N», media de
     80 o algo más; alguna foto con ruido de color puede no llegar en WebP y quedarse en 100.

## 2026-10-08 · Entrega 6: medir la pérdida (v0.7.0, sin publicar)

- Al plantearla, salió que libjxl, dentro desde la 5b, trae **SSIMULACRA 2** (y Butteraugli) con
  licencia BSD. El cliente eligió SSIMULACRA 2 con PSNR y SSIM, un modo «Diferencias», medir opcional
  en Lotes y **la calidad por nota en esta misma entrega** ([ADR 0022](adr/0022-medir-la-perdida.md)).
- **SSIMULACRA 2**: `crates/avifjxl/c/medir.cc` compila `tools/ssimulacra2.cc` de libjxl y la llama
  con píxeles en memoria. **Igual a 8 decimales que la herramienta oficial**: 56 de 56 en
  `make equivalencia`.
  - Cuesta 4 s y 1,75 GB con 12 MP en el VPS, como la oficial. Por eso se mide una a la vez en todo
    Apolo, y en el Estudio después de la vista previa, cancelable por generación.
- **PSNR, SSIM y los dos mapas**, escritos en `crates/nucleo/src/medir.rs`. El de estructura saturaba
  con ×4 y pasó a ×2, al verlo en una captura.
- **La calidad por nota**: búsqueda binaria de 0 a 100 en `salida::codificar`; la orden lleva la
  calidad encontrada. Se cambió para no probar la 100 la primera: era lenta, y avifenc avisaba con
  `-q 100`.
- Servicio (`medir`, mapa por píxeles), Tauri y `apolo-dev`; Lotes con nota por fila, nota media y
  las de peor nota; CLI con `apolo medir`, `-apolo_objetivo` y `apolo lote --medir --objetivo`.
- En la interfaz, el selector del mapa apretaba la cabecera y ocultaba el nombre: pasó dentro del
  comparador.
- Verificado: `make comprobar`, `make equivalencia` (la nota, 56 de 56), 53 pruebas e2e y capturas.

## 2026-10-08 · v0.6.0 y v0.6.1 publicadas

- **v0.6.0 publicada** tras revisar el borrador: 22 ficheros con sus sumas, 14 firmas válidas en
  `latest.json` (verificador de minisign rehecho en Python), y la CLI de la Release igual que
  avifenc y cjxl.
- Al revisarla, un JPEG hecho con ffmpeg (empieza con un comentario, `FF D8 FF FE`) no se pasa a
  píxeles en cjxl, ni en el oficial: a la deuda. Y la comparación a mano con `$o` sin partir en zsh
  dio falsos «distintos», trampa ya conocida (`${=o}`).
- **Prueba guiada, paso 1:** «Sin pérdida» en AVIF después de bajar la calidad daba «avifenc
  terminó con el código 1». La orden llevaba `-q 40 -l`, que avifenc rechaza. Arreglado: un control
  apagado no cuenta en la orden (AVIF con `-l`; cjxl con un JPEG que recomprime sin pérdida), con
  una prueba e2e de su recorrido. Y la barra de la descarga ya no se ve llena antes de empezar.
- El cliente preguntó si AVIF y JPEG XL habían tocado la 5a: no. Entre la v0.5.0 y la v0.6.0 no
  cambia ni una línea de los codificadores de WebP, JPEG, PNG y QOI ni del proceso, y la
  equivalencia y las e2e de esos formatos siguen en verde.
- **v0.6.1 publicada** con los dos arreglos, revisada igual.
- **Prueba guiada con la v0.6.1, completa**:
  - AVIF y sus controles («Sin pérdida» ya sin error);
  - JPEG XL con un JPEG, sin pérdida y con calidad;
  - comparar AVIF con WebP;
  - exportar y volver a abrir AVIF y JPEG XL con transparencia;
  - Lotes con WebP y AVIF y «el más ligero», con los mismos números que en el VPS.
  - El cliente notó que el lado izquierdo nuevo copia los ajustes del derecho (los de AVIF del paso
    1): es así a propósito, y le pareció bien.
- **AVIF en Mac, igual que el oficial**: `apolo avif` de la v0.6.1 frente al avifenc 1.4.2 de
  `macOS-artifacts.zip`, 16 de 16, en el Mac del cliente con un script de bash pegado en la
  Terminal (descargado con curl, sin cuarentena).

## 2026-10-07 (noche) · Entrega 5b: AVIF y JPEG XL (v0.6.0, sin publicar)

- El cliente eligió **las bibliotecas enlazadas dentro**, la opción recomendada, frente a llevar los
  binarios oficiales al lado ([ADR 0021](adr/0021-avif-y-jpeg-xl.md)).
- Medido antes: avifenc compilado con gcc da lo mismo que el oficial (40 de 40); **cjxl solo con
  clang 18** (27 de 27), que es como sale el oficial. En el VPS no hay sudo: LLVM 18 descomprimido
  en `~/.local/llvm18`, con una libtinfo 5 de pega (trampas.md).
- **`crates/avifjxl`**:
  - libavif 1.4.2, aom 3.14.1, libyuv y libjxl 0.12.0 con sus dependencias, en diez submódulos;
  - un solo proyecto de CMake, con zlib y libpng una vez, el JPEG de mozjpeg-sys y el sharpyuv de
    libwebp-sys;
  - los `main` de avifenc, avifdec, cjxl y djxl con otro nombre, llamados con los argumentos de la
    orden;
  - los `exit()` de cjxl vuelven con `longjmp`, y la salida de avifenc se calla dentro de Apolo.
- **El núcleo**: `OpcionesAvif` y `OpcionesJxl`, con las opciones del panel y las demás tal cual;
  leer AVIF y JXL con avifdec y djxl; los motores con sus versiones.
- **La interfaz**: los dos formatos en el Estudio y en Lotes, con sus controles; los deslizadores
  enseñan el valor de la herramienta; la calidad de cjxl se apaga si recomprime un JPEG sin pérdida.
- **La CLI**: `apolo avif` y `apolo jxl` son avifenc y cjxl tal cual; Apolo solo interviene con
  sus opciones o con entradas que la herramienta no abre.
- Errores míos que cazaron las pruebas o CI:
  - `--opción=valor` de cjxl se guardaba con el valor repetido (la prueba de ida y vuelta);
  - el primer commit guardó los submódulos en la punta de su rama, no en la etiqueta (trampas);
  - en Linux ARM64 no enlazaba por `+whole-archive`, y en Windows libpng no encontraba zlib.h
    al generar su configuración con el awk de Git (trampas).
- Verificado:
  - `make comprobar`;
  - `make equivalencia`: **376 de 376 con avifenc y 280 de 280 con cjxl**, y las demás iguales,
    también en CI;
  - 49 pruebas e2e (eran 43);
  - capturas del panel de los dos formatos; sin desvío de color (PSNR igual en los tres canales).
- Abierto (deuda): la ventana sin ver; la equivalencia en macOS y Windows; rutas con tildes en
  Windows; los mapas de ganancia de los JPEG.

## 2026-10-07 (tarde) · Entrega 5a: JPEG, PNG, QOI y el proceso (v0.5.0)

- El cliente eligió las cuatro respuestas recomendadas ([ADR 0020](adr/0020-mas-formatos-y-proceso.md)):
  - dos versiones (AVIF y JPEG XL, en la v0.6);
  - la misma promesa que con cwebp para cada formato;
  - un formato por lado en el comparador;
  - «solo el más ligero» en Lotes.
- **JPEG**:
  - el `main` y el `parse_switches` de cjpeg 4.1.5 trasladados sobre `mozjpeg-sys`;
  - la imagen leída como cjpeg (gris, sin componer la transparencia, sin gamma, con sus
    marcadores);
  - `make cjpeg-oficial` compila el cjpeg de referencia con una libpng, todo desde la fuente.
  - **816 de 816 iguales.**
- **PNG**: `oxipng` 10.2.1 con sus opciones convertidas como su propio binario; libdeflater fijada
  a la de su `Cargo.lock`. **351 de 351.**
- **QOI**: `qoi_encode` de qoi.h trasladado (el crate da otros bytes) y la lectura de stb_image.
  **13 de 13.**
- Errores míos que cazaron las pruebas (a trampas.md):
  - el perfil sRGB de cjpeg copiado a mano, con 4 bytes de menos;
  - la codificación aritmética, que el oficial no trae;
  - el rango −3..2 de QOI, que debía ser −2..1.
- **Proceso** para todos los formatos: enderezar (pasa aquí), recortar, redimensionar
  (`fast_image_resize`, Lanczos3, lineal y premultiplicado) y paleta (libimagequant).
- **`salida::Ajuste`** guarda las opciones de todos los formatos, y los presets lo guardan entero
  (los de antes se siguen leyendo).
- **El servicio** va por imagen y lado.
- **La interfaz**:
  - un formato por lado;
  - el panel con los controles de los tres formatos y el grupo Proceso;
  - Lotes con una lista de salidas y «solo el más ligero».
- **La CLI**: `apolo jpeg`, `apolo png`, `apolo qoi`, y `apolo lote --formato --mas-ligero`. Con la
  carpeta de prueba, «el más ligero» guarda 20 WebP, 3 PNG y 1 JPEG: el pixel art y el GIF, que en
  WebP crecían, salen en PNG un 70 % más ligeros.
- `git push` dio «Internal Server Error» tres veces seguidas; esperando un minuto, pasó (trampas).
- Verificado:
  - `make comprobar`;
  - `make equivalencia` (las cuatro herramientas);
  - 43 pruebas e2e;
  - capturas.
- **Prueba guiada en el Mac del cliente**, con la v0.5.0 recibida por el actualizador y la carpeta
  de prueba regenerada. Salieron bien los cinco pasos: JPEG, PNG y QOI, comparar formatos,
  redimensionar, y un lote con dos formatos y «el más ligero».
  - Pidió tres retoques, hechos para la v0.5.1:
    - el «%» del ahorro que bajaba de línea;
    - el hover de los selectores segmentados, que pisaba el fondo de la opción elegida;
    - «Volver al original» como botón.
- **Publicada la v0.5.0** cuando el cliente lo dijo. Antes de publicar:
  - CI y los 11 trabajos de publicar, en verde;
  - las sumas cuadran;
  - las 14 firmas de `latest.json` son válidas;
  - `apolo jpeg` de la Release da el mismo fichero que cjpeg.
- **No verificado**: nada en la ventana (lo verá el cliente), BMP, GIF y Targa en cjpeg, y lotes
  grandes con varios formatos (deuda).

---

## 2026-10-07 · Prueba de Lotes en el Mac, y la v0.4.1

- El cliente probó Lotes en su Mac (v0.4.0) con la carpeta de `pruebas/lotes/generar.sh`, que se
  bajó del VPS. Salieron bien siete pasos: elegir carpetas, soltar sin que el Estudio se lo quede,
  preset, convertir (24 + 1 rota, −76 %, dos que crecen), mostrar en la carpeta, repetir sin pisar
  y cancelar. La CLI no la tenía.
- Pidió tres cosas, hechas:
  - el desplegable «Formato» en Lotes, como en el Estudio;
  - «Cancelar» y el resumen cancelado en rojo.

  Y de la prueba salió una tercera: «Mostrar en la carpeta» abría la subcarpeta de la última
  imagen, y ahora enseña la carpeta de salida.
- Preguntó si la CLI se puede instalar desde un repositorio. Hoy no. Queda anotado para el futuro
  (Homebrew con un tap propio, primero) en siguiente.md.
- **Publicada la v0.4.1** con todo eso y la barra de la descarga. Antes de publicar:
  - CI en verde, también `comprobar` sobre el mismo commit;
  - las sumas y las 14 firmas de `latest.json`, verificadas;
  - el endpoint responde 0.4.1.

---

## 2026-10-07 · La primera actualización de verdad, y su barra

- El cliente **se actualizó de la v0.3.3 a la v0.4.0 desde la banda**, sin reinstalar. Saldada en
  macOS la deuda más alta.
- Avisó de que la barra de la descarga «no funciona bien»: avanzaba a saltos o iba por detrás.
  - Primero se descartó lo evidente: GitHub manda `Content-Length` (11,1 MB) y el plugin pasa bien
    los datos.
  - Se reprodujo en el navegador haciendo la descarga simulada parecida a la real. Con eso, la barra
    iba hasta 41 puntos por detrás del número.
  - La causa: un aviso por trozo, cientos por segundo, y cada uno reiniciaba la transición CSS
    ([trampas](trampas.md)).
  - El arreglo: redibujar solo cuando cambia el porcentaje entero, y quitar la transición. Con una
    transición de 80 ms aún iba 19 puntos por detrás.
  - Una prueba e2e compara la barra pintada con el número.
- Verificado: `make comprobar` y 31 pruebas e2e. Sin publicar: sería la v0.4.1.
- Para que el cliente pruebe Lotes en su Mac, `pruebas/lotes/generar.sh` fabrica con ffmpeg una
  carpeta de prueba: 25 imágenes sintéticas en subcarpetas (JPG, PNG con alfa, HEIC, TIFF, BMP, GIF,
  WebP), una rota, ocultos de macOS que no deben contar, y 48 fotos de 12 megapíxeles para cancelar.
  Pasada por `apolo lote`:
  - 24 convertidas y 1 fallida, 12,9 MB → 3,1 MB;
  - el pixel art y el GIF de patrón pesan unas cuatro veces más en WebP con pérdida.

  De ahí salió un arreglo pequeño de la CLI: con las opciones por defecto escribía «cwebp » con un
  espacio colgando.

---

## 2026-10-07 · Entrega 4: Lotes (v0.4.0)

- El cliente instaló la v0.3.3 a mano, y «Buscar ahora» dice «Ya tienes la última versión.». La
  actualización de verdad se verá con la siguiente versión de las entregas, no con una v0.3.4 aparte.
- Decidió dejar la clave del actualizador en el VPS, sabiendo los riesgos (ADR 0018, deuda).
- Para Lotes eligió las cuatro respuestas recomendadas ([ADR 0019](adr/0019-lotes.md)):
  - una carpeta elegida, con las subcarpetas;
  - si el nombre existe, se añade un número;
  - las que crecen se guardan y se señalan;
  - `apolo lote` en la CLI ya.
- Hecho:
  - `nucleo::lote`: recoger, no pisar con `create_new`, paralelo con `thread::scope`, cancelar y el
    resumen;
  - en el servicio, empezar, estado y cancelar, por Tauri y por HTTP;
  - la sección Lotes;
  - `apolo lote`;
  - `tauri-plugin-opener` para «Mostrar en la carpeta»;
  - el Estudio solo se queda lo que se suelta si es la sección que se ve.
- Verificado:
  - `make comprobar`;
  - 29 pruebas e2e;
  - 7 pruebas del lote en el núcleo, 1 en el servicio y 3 de la CLI;
  - **la CLI da los mismos bytes que el cwebp 1.6.0 oficial**, también con `-metadata all` y en una
    subcarpeta;
  - capturas de la sección.
- **Publicada la v0.4.0** cuando el cliente lo dijo. El borrador se revisó antes:
  - los 11 trabajos en verde;
  - las sumas cuadran;
  - las 14 entradas de `latest.json` tienen firmas válidas;
  - la CLI bajada de la Release dice 0.4.0.

  El endpoint del actualizador responde ya 0.4.0.
- La página de las propuestas de icono se guardó de recuerdo en
  `empaquetado/iconos/propuestas/propuestas-icono.html`, y se borró el artefacto publicado, como pidió
  el cliente.
- **No verificado**: Lotes en la ventana (diálogos, soltar, mostrar en la carpeta) y lotes grandes
  (deuda).

---

## 2026-10-07 · El actualizador (v0.3.3)

- El cliente pidió, antes de Lotes, **actualizar desde la propia aplicación como en Esfinge**, y
  esperar para publicar. Respondió a cuatro preguntas:
  - versiones normales, no pre-release;
  - el `.deb` se instala pidiendo la contraseña;
  - dos pasos, como Esfinge;
  - la clave, en GitHub y una copia en su bóveda.

  Todo queda en la [ADR 0018](adr/0018-actualizarse-sola.md).
- Hecho:
  - `tauri-plugin-updater` y `tauri-plugin-process`;
  - la puerta de 24 h y los ajustes guardados en `ajustes.json`. El servicio pasa a recibir la
    carpeta de configuración, y `apolo-dev` pasa de `--presets` a `--config`;
  - la banda (`Novedad.tsx`) y la sección Actualizaciones en Ajustes;
  - el caso traslocado de macOS;
  - en `publicar.yml`: la firma, `prerelease: false`, y un paso que repasa `latest.json`;
  - la clave minisign (contraseña hexadecimal) en los secretos de GitHub. La copia está en
    `~/.config/apolo/claves/`.
- Verificado aquí:
  - `make comprobar`;
  - 25 pruebas e2e, 3 de ellas nuevas con una novedad simulada (`?novedad=9.9.9`);
  - capturas de la banda;
  - licencias de las dependencias nuevas;
  - la clave, firmando un fichero.
- La prueba «pegar una orden» fallaba por tiempo con la máquina cargada: `-lossless -z 9` tarda 4 s
  en depuración ([trampas](trampas.md)). Ahora tiene su propio plazo.
- CI en verde, también `publicar.yml` lanzado a mano: la ventana compila con el plugin, y los siete
  paquetes del actualizador salen con su `.sig`. **Las siete firmas, verificadas** contra la clave
  pública.
- **Publicada** cuando el cliente dio el visto bueno, ya como versión normal. Al publicar:
  - los 11 trabajos en verde, y el paso de `latest.json` también;
  - las sumas del borrador cuadran;
  - las 14 entradas de `latest.json` apuntan a `releases/download/v0.3.3/…` y sus firmas son
    válidas;
  - `releases/latest/download/latest.json` responde 0.3.3.
- **No verificado**:
  - una actualización real (v0.3.4).

---

## 2026-10-07 · Textos tras probar la v0.3.2

- El cliente probó la v0.3.2 en su Mac: «está todo perfecto», incluida su foto HEIC del iPhone.
- Pidió dos textos:
  - «Distinto de cwebp» pasa a ser una frase corta según el caso: «Enderezada: cwebp no la gira» o
    «cwebp no abre HEIC» (con el formato de la imagen);
  - la nota de vista reducida pasa a decir «Vista reducida al XX %: clica aquí para ver al 100 % y
    apreciar más detalle».
- Saldada la deuda «HEIC sin probar con fotos reales» en macOS.

---

## 2026-10-07 · v0.3.2 publicada, tras un corte

- La sesión se cortó con la v0.3.2 a medio publicar: el trabajo de macOS había caído por un **HTTP
  502** de GitHub al volver a subir el `.dmg`. Con `gh run rerun --failed` pasaron los 11 trabajos.
  `publicar.yml` reintenta ya esa subida.
- Antes, la primera vez, macOS no enlazaba: `___cpu_indicator_init`. Era la detección de AVX2 de
  libde265, que en macOS pide compiler-rt. Se apagó AVX2 en macOS y se compila para macOS 11.
- Verificado: las sumas del `.dmg` y de la CLI cuadran con `SHA256SUMS.txt`, y la CLI de Linux
  bajada de la Release pasa el HEIC de ejemplo a WebP.

---

## 2026-10-06 (noche) · v0.3.2: los arreglos de la prueba y HEIC

- **Los siete arreglos de la prueba**:
  - cabecera con aire;
  - pesos con etiquetas, ahorro y barra;
  - **el rebote al hacer zoom**: el `onWheel` de React es pasivo, y ahora hay un oyente nativo no
    pasivo, más `gesturechange` para el pellizco de WebKit y `overscroll-behavior: none`;
  - aviso de vista reducida;
  - orden con rutas completas;
  - sección Presets;
  - «Distinto de cwebp» con el motivo.
- **Un riesgo que no salió en la prueba**: con un `.webp` de entrada, la orden y el nombre propuesto
  eran `foto.webp -o foto.webp`, que sobrescribían el original. Ahora sale `foto-apolo.webp`.
- **HEIC** (ADR 0017), pedido por el cliente:
  - `crates/heic`, con libde265 v1.1.3 y libheif v1.23.6 como submódulos, compiladas por su
    `build.rs` con CMake (instalado con pip en `~/.local/bin`), y enlaces a mano;
  - el EXIF se deja en orientación 1 porque libheif ya endereza;
  - el modo «embebido» de `libheif-sys` no sirve: no trae HEVC.
- Verificado:
  - la foto de ejemplo de libheif se decodifica y pasa a WebP con sus colores;
  - 20 pruebas de Playwright, con una de HEIC.
- **No verificado**: HEIC en las otras cinco plataformas (lo dirá CI) ni con una foto real de iPhone.

---

## 2026-10-06 (noche) · Fin de la prueba guiada, sobre la v0.3.1

- El cliente vio bien el icono del volumen y la ventana nueva.
- **Paso 4, abrir**: abre bien arrastrando y con «Abrir otra…»; la cabecera, el comparador, los
  pesos y la orden están bien.
- **Paso 5, comparador**: deslizador, zoom, desplazamiento, ajustar, 100 % y lado a lado bien.
  - Con calidad 5 «apenas» veía diferencia en la vista ajustada, y sí al acercarse: la vista
    reducida promedia los defectos.
  - **Fallo**: la ventana rebota al hacer zoom.
- **Paso 6**: copiar y pegar la orden; el preset se guarda; exportar pesa lo prometido. **El fichero
  exportado por la ventana es idéntico al de cwebp** con la misma orden, comprobado por el cliente
  con `cmp`.
- **Paso 7**: una foto de iPhone (HEIC convertida a JPEG con `sips`) sale tumbada con aviso, y al
  enderezarla queda derecha.
- **Siete arreglos** a la lista de la v0.3.2 (siguiente.md):
  - cabecera con más aire;
  - pesos con diseño;
  - el rebote al hacer zoom;
  - el aviso de vista reducida;
  - la orden con rutas completas;
  - una sección de Presets;
  - un texto mejor que «Con extras de Apolo».
- Pendiente: que el cliente diga si sube leer HEIC.

---

## 2026-10-06 (noche) · v0.3.1: la ventana de Esfinge, el disco y el instalador de Windows

- El cliente probó la v0.3.0 en su Mac:
  - la ventana del `.dmg` estaba bien;
  - el vidrio estaba bien, «aunque muy sutil»; se deja como el del sistema;
  - el Dock estaba bien.

  Pidió el icono del volumen como el de Esfinge, identidad en Windows y **la ventana como la de
  Esfinge**: «fíjate en cómo es la ventana de Esfinge para hacerla igual en Apolo».
- **Disco**: `disco.svg`, la carcasa de Esfinge con el sol. CI lo convierte en `.icns` y
  `icono-volumen.sh` lo mete en el `.dmg` de Tauri, que no deja elegirlo.
- **Windows**: NSIS en español, con `lateral.bmp` (164×314) y `cabecera.bmp` (150×57).
  `rasterizar.mjs` ahora escribe BMP de 24 bits.
- **Ventana**: la especificación de Esfinge, sacada de su CSS:
  - barra lateral de 225 px, con el hueco de los semáforos de 52 px;
  - sello de 26 px y título de 20;
  - filas de 38 px con iconos de línea de 18 (caja de 18, trazo de 1,4);
  - Ajustes abajo y la firma al pie;
  - cabecera de 52 px con el título a la izquierda;
  - botones de radio 9 con línea de 0,5 px, segmentado y campos de 30;
  - tarjetas de 14 px;
  - variantes de Windows y Linux.
- **Token nuevo**: `--barra-encima`. La prueba de contraste lo cazó un punto más oscuro de lo que
  aguantan los textos.
- Verificado: 16 pruebas de Playwright, capturas en claro y oscuro, BMP vistos en el navegador y
  `make comprobar`.
- **No verificado**: el disco en un Mac y el instalador en un Windows.

---

## 2026-10-06 (noche) · Prueba guiada, y la entrega 3: identidad

- **Prueba guiada con el cliente** en su Mac con Apple Silicon:
  1. La CLI de la v0.2.0 arranca y es universal.
  2. **Equivalencia con el cwebp 1.6.0 de Google para Mac ARM: 25 de 25**, con WebP, PNG y JPEG.
     Salda en parte la deuda de «solo Linux».
  3. El `.dmg` se instala. Hubo que pulsar «Abrir igualmente» en Privacidad y seguridad, que es el
     camino de macOS 15. La ventana se abre.
- Ahí el cliente pidió parar:
  - el `.dmg` pedía aceptar una licencia;
  - la ventana del `.dmg` debía tener identidad «como Esfinge»;
  - el icono, «más épico, más Apolo»;
  - la aplicación «apenas tiene diseño».

  Eligió identidad nativa con marca, ahora y antes de Lotes, y sin licencia en el `.dmg`
  (ADR 0015).
- **Entrega 3**:
  - **Icono**: cuatro propuestas en la familia de Esfinge (sol con laurel, perfil, lira, arco),
    con una segunda vuelta para el sol y el arco, en una página de comparación. Eligió **el sol
    con laurel**.
  - **El oro del sol** `#ffc83d` en el tema, con piedra encima, y una prueba de que el blanco no
    sirve.
  - **Vidrio en macOS** con `macOSPrivateApi` (ADR 0016) y la orden `plataforma`.
  - **Sello, firma, bienvenida y ficha** en «Acerca de».
  - **Fondo del `.dmg`** a 1x y 2x, unidos en TIFF por CI, y sin licencia.
  - `make iconos` y `make ventana-dmg`, con el Chromium de Playwright, como Esfinge.
- **Verificado**:
  - 16 pruebas de Playwright;
  - el contraste, con una prueba nueva;
  - capturas en claro y oscuro;
  - la ventana del `.dmg`, simulada.
- **Fallos del camino**:
  - la marca a trazo parecía un insecto;
  - el dorado se apagaba al pasar el ratón por la sección activa (especificidad CSS);
  - un `make comprobar | grep` dio por buena una puerta en rojo, que va a trampas.
- **No verificado**: el vidrio, el `.dmg` y el Dock en un Mac de verdad. Es el paso siguiente de la
  prueba guiada.

---

## 2026-10-06 (noche) · La v0.2.0, primera pre-release

- El cliente preguntó si se podían hacer ya las Releases. Se podía; se le explicó lo que faltaba
  para una 1.0 y pidió **la v0.2.0 con la CLI incluida**. ADR 0014.
- `publicar.yml`:
  - compila también la CLI de los seis objetivos (universal con `lipo` en macOS);
  - con la etiqueta, la cuelga en la Release junto a `SHA256SUMS.txt` y a las notas de
    `.github/notas/v0.2.0.md`;
  - las 0.x salen como pre-release en borrador.
- Se probó antes lanzándolo a mano, se etiquetó, se revisó el borrador y se publicó.
- La notas decían «funciona» y se corrigieron antes de publicar: la ventana no la ha abierto nadie.
- Verificado: la CLI bajada de la Release cuadra con su suma y da el mismo fichero que cwebp.
- **No verificado**: ningún instalador abierto.

---

## 2026-10-06 (tarde y noche) · Entrega 2: el Estudio

- El cliente eligió en tres preguntas, las tres como se recomendaban:
  - original contra resultado, no A contra B;
  - niveles en secciones plegables;
  - presets como ficheros JSON compartidos con la CLI.
- **Núcleo**:
  - `orientacion.rs`: enderezar, ADR 0012, que pidió el cliente al cerrar la mañana;
  - `vista.rs`: los píxeles RGBA para enseñar;
  - `presets.rs`: `…/Apolo/presets/*.json`;
  - `cwebp::leer_desde`: opciones encima de un preset;
  - el prefijo `-apolo_` para las opciones propias.
- **`crates/servicio`**: el Estudio sin ventana, con las imágenes abiertas, la vista previa con
  generaciones, exportar y los presets.
- **`crates/dev`** (`apolo-dev`): el servicio por HTTP.
- **`src-tauri`**: las mismas órdenes, el protocolo `apolo://` para los píxeles, el diálogo de
  abrir y guardar, y arrastrar y soltar. ADR 0013.
- **Interfaz**:
  - comparador en canvas, con deslizador, lado a lado, zoom con la rueda y arrastre;
  - panel pintado desde un esquema de 36 controles, con explicación de cada uno;
  - barra con el peso, el ahorro, el PSNR y la orden cwebp, para copiar y para pegar;
  - aviso de foto girada;
  - Ajustes con los presets guardados.
- **CLI**: `-apolo_preset <nombre>` y `apolo presets`.
- **Verificado**:
  - 14 pruebas de Playwright en claro y oscuro;
  - pruebas de servicio, orientación y presets;
  - `-apolo_preset` da el mismo fichero que las opciones escritas a mano;
  - capturas miradas en los dos temas.
- **Fallos que salieron por el camino**:
  - el contador de generación global (al recargar se cancelaba todo);
  - la tabla de la prueba de orientación, con la 6 y la 8 cambiadas;
  - `-apolo_enderezar` en la CLI no leía el EXIF;
  - el damero asomaba por el borde;
  - Playwright esperaba diez minutos por un 405.

  Cuatro trampas nuevas.
- CI en verde a la primera: `src-tauri` compila en Linux con las órdenes nuevas, Playwright pasa
  también en GitHub y los seis instaladores salen (ejecución 37494979883).
- **No verificado**: que la ventana funcione. Compilar no es abrirla: lo tiene que abrir el cliente.

---

## 2026-10-06 (tarde) · Entrega 1: el mismo fichero que cwebp

- Se leyó `examples/cwebp.c` y los lectores de `imageio/` de libwebp 1.6.0 enteros, y se portaron:
  el bucle de opciones (`cwebp::leer`, con `strtol` en base 0 y `-preset` que reescribe lo
  anterior), el `main()` desde la lectura hasta el fichero (`webp::codificar`), los metadatos
  (`metadatos::escribir`) y los lectores (`entrada/`).
- JPEG con mozjpeg (el decodificador de libjpeg-turbo). nasm compilado de fuente en `~/.local`, sin
  sudo.
- **`make equivalencia`**: descarga el cwebp 1.6.0 de Google, comprueba su sha256 y compara 29
  imágenes generadas × 35 combinaciones. Primera pasada: 908 iguales. Fallaban el ICC (libpng
  descarta perfiles inválidos) y el TIFF (libtiff premultiplica el alfa). Corregido: **1015 de
  1015 idénticos**. Corre también en CI (trabajo `equivalencia`).
- Pruebas sin cwebp: sin pérdida conserva los píxeles, redimensionar, cancelar y las opciones en
  JSON. Ida y vuelta preset ⇄ orden cwebp en 12 combinaciones.
- ADR 0011 (leer como cwebp). Cinco trampas nuevas y siete apuntes de deuda, casi todos «sin
  comprobar».
- CI en verde: la equivalencia también en GitHub (1015/1015), y `publicar.yml` compila con mozjpeg
  en las seis máquinas, Windows ARM64 incluido.
- **No verificado**: la equivalencia fuera de Linux x86-64.
- Al cerrar, el cliente pidió **enderezar según el EXIF como opción**: ADR 0012, apuntado en la
  entrega 2. Se retoma con la entrega 2 la tarde del mismo día.

---

## 2026-10-06 · Planteamiento y cimientos

- **Planteamiento con el cliente**, en cuatro rondas de preguntas. De ahí salen las diez primeras
  ADR: Tauri 2 + Rust, libwebp enlazada, WebP más el resto de Squoosh, Estudio y lotes, los extras
  (redimensionar, paleta, CLI, mapa de diferencias), **GPLv3 y repositorio público** (empezó como
  privado y a la venta; cambió a gratuito y público, y eso permitió usar libimagequant), aspecto del
  sistema, español con i18n, sin firmar por ahora y seis objetivos con ARM.
- Por qué no Go + Wails como Esfinge: los códecs son C/C++ y Rust; por cgo serían un suplicio y
  OxiPNG no existe en Go ([ADR 0001](adr/0001-tauri-y-rust.md)).
- **Entrega 0**: documentos vivos con el sistema de Esfinge; workspace de Cargo (`nucleo`, `tema`,
  `cli`, `src-tauri`); interfaz React con i18n y la carcasa (Estudio, Lotes, Ajustes); tokens
  generados desde Rust con la prueba de contraste; icono provisional; `comprobar.yml` y
  `publicar.yml`; repositorio `webcafeina/Apolo`.
- Verificado aquí: `make comprobar` en verde (fmt, clippy, pruebas de núcleo y tema, contraste,
  tokens al día, build y test de la interfaz). `apolo --version` dice **libwebp 1.6.0**. La primera
  paleta no pasaba el contraste en 14 parejas; se ajustó contra la peor superficie de cada modo.
- **No verificado aquí**: la ventana. El VPS no tiene `libwebkit2gtk-4.1-dev` y no hay sudo; se
  compila en CI ([deuda](deuda.md)).
- Rust instalado con rustup en `~/.cargo`, sin tocar el sistema.
- **CI**: `comprobar.yml` en verde a la primera, con la ventana. `publicar.yml` cayó en los cinco
  trabajos por `bundle.category` («Graphics» → «GraphicsAndDesign», a [trampas](trampas.md)), y a la
  segunda salió verde: DMG universal, NSIS x64 y ARM64, `.deb` y AppImage amd64 y arm64.

---

## Plantilla

```
## AAAA-MM-DD · <título>

- Qué se hizo o se decidió.
- Qué se verificó, y con qué.
- Qué queda abierto (→ mover a siguiente.md o deuda.md si procede).
```
