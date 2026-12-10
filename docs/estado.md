# Estado

Última actualización: **2026-12-10**

## Dónde se paró, y por dónde se sigue

> **PARADA AQUÍ (2026-12-10, tarde): la v1.1.5, publicada** (11:16 UTC, con el sí del cliente). Solo lleva la
> ADR 0042: en Fedora con el `.rpm`, la ventana instala la actualización con `pkexec dnf install -y` (RPM 6.1 de
> Fedora 45 no instalaba sin la clave dada de alta; le pasó al cliente con la 1.1.4 en su Fedora KDE). Visto antes
> con una compilación de prueba (rama `prueba-rpm-dnf`, ya borrada). Borrador revisado entero (51 ficheros, 50
> sumas, 20 copias, firmas y procedencia, el `.rpm` con el código de dnf, el sol igual que en la 1.1.4). Web,
> Homebrew, registro MCP, recetas, Chocolatey y winget (PR **#502491**) en verde. **Nuevo en Security**: tres avisos
> de `css-what` en la web, a la deuda (decisión del cliente: esperar a `svgo`/Astro). El cliente instaló la 1.1.5
> desde cero en su Fedora KDE con doble clic en Discover: «funciona bien». **Siguiente**: ver que la 1.1.5 se
> actualiza sola en Fedora llega con la próxima versión.

> **2026-12-10, mañana: la v1.1.4, publicada** (08:16 UTC, con el sí del cliente). El trabajo de macOS que
> faltaba salió al tercer intento y `publicar.yml` acabó en verde con los seis humos. Borrador revisado entero: 51
> ficheros con los nombres de la 1.1.3, 50 sumas, 20 copias idénticas, 9 `.sig` y las 18 plataformas de
> `latest.json` con firma válida, procedencia 51/51, `apolo` y `apolo-mcp` 1.1.4, y el sol con la CLI de la Release
> da los mismos bytes que la web en los cuatro formatos (SVG 6.992, nota 87,2). Al publicar: web (portada y guía de
> vectorizar con la 1.1.4), Homebrew, registro MCP, recetas, Chocolatey y winget (PR **#502370**, espera
> moderador), todo en verde. Security sin novedades. **Siguiente**: que el cliente vea la 1.1.4 actualizando
> (sobre todo vectorizar en su Mac), y lo que diga `siguiente.md`.

> **2026-12-09**: Security sin novedades (los 7 de Scorecard de siempre). **Chocolatey aprobó la 1.1.2 y la 1.1.3
> el 2-dic.** La prueba de `choco install apolo` (el marcador del gestor) **queda aplazada por decisión del cliente**:
> su Windows tiene Apolo instalado con el instalador de la web; se hará si algún día lo instala con Chocolatey.
> **winget**: el #491138 pasó toda la validación y espera moderador (New-Package) desde el 27-nov. **`serde_json`
> 1.0.157** por tres avisos nuevos, en `main` y para la próxima versión (decisión del cliente, `siguiente.md`). **Vectorizar al
> nivel de Vectorizer.ai** (el cliente: «no solo mejorar el logo para Aldea»): **hecho en el motor, sin publicar** (ADR
> 0041, diecisiete cambios). En los 49 dibujos con referencia de Vectorizer.ai, **86,2 frente a 80,7** (el motor de la 1.1.3,
> 73,9), con menos peso que ellos (0,67 MB frente a 1,11). El cliente vio la galería (artefacto privado «Apolo frente
> a Vectorizer.ai», con Aldea y las dos tarjetas a petición suya): «en general lo veo bastante bien». **El texto pequeño
> de Aldea ya sale macizo** (punto 14, aceptado por el cliente) y **el cohete ya gana** (punto 15); el arcoíris, de 82,1 a 87,3
> (punto 16; Vectorizer.ai 87,9), y la bici y el café de OpenMoji pasan por encima. Quedan 2 casos a más de un punto
> por debajo: librería (−1,7) y pizza (−1,7), sin defecto que se vea (ruido de la nota). **El cliente da el vectorizado por bueno (9-dic)**; lo que queda es
> publicarlo en la próxima versión, con `serde_json` 1.0.157 en las notas, cuando el cliente lo diga. Si se vuelve al motor: `laboratorio/vectorizar/salida-variantes/variantes.sh
> "nombre:VAR=x …"` y `comparar.py final11 nombre -d` (fuera de git; `final11.csv` es el banco de ahora, 86,19), con el
> entorno de clang del Makefile. Cada cambio que se queda: constante, mismo resultado que la variante, punto en la ADR
> 0041, `make comprobar`, commit, CI, Security, y la galería con `galeria/construir.py <csv>` y `publish_files`.

> **PARADA AQUÍ (2026-11-27, 12:49 UTC): v1.1.3 PUBLICADA.** Borrador revisado: 50/50 sumas, 20 copias con
> nombre fijo idénticas, `latest.json` con 18 plataformas y 18/18 firmas con URL de la v1.1.3, procedencia 52/52,
> CLI `apolo 1.1.3`, scripts del repositorio dentro del `.deb` y del `.rpm`, el sol con los bytes de la web (81,7) y
> las seis pruebas de humo en verde. **Al publicar, todo solo y en verde**: web (con la frase del repositorio), APT,
> RPM (`dnf` ve la 1.1.3), PKGBUILD, cask y fórmula, registro MCP, `latest.json` y plugin en 1.1.3. **Primera vez de
> `canales.yml` de verdad**: Chocolatey aceptó la 1.1.3 (con la 1.1.2 aún en moderación) y winget abrió el
> [#491138](https://github.com/microsoft/winget-pkgs/pull/491138), cerró el #491053 y firmó el CLA solo. **Comprobada por
> el cliente**: Mac y Windows se actualizan solos, y en Ubuntu y Fedora, tras actualizar desde la ventana, aparece el
> repositorio y `apt`/`dnf` lo leen. Falta: `choco install apolo` en la VM de Windows cuando Chocolatey apruebe la
> 1.1.3 (el marcador del gestor; la 1.1.2 está lista para revisión humana y la 1.1.3 en sus pruebas automáticas). Aldea, aplazado.

> **PARADA AQUÍ (2026-11-27): la 1.1.3, preparada para etiquetar** («Vamos con la 1.1.3», el cliente). Versión a
> 1.1.3, notas en `.github/notas/v1.1.3.md` (Linux con el repositorio, Chocolatey sin actualizarse sola, cookie y
> url), la frase de la web en `descargar.ts`. Sin capturas ni medidas nuevas: ni la interfaz ni el motor cambian
> (las cifras de la web dicen «medido con apolo 1.1.2», y es verdad). El run `Web` del push se cancela a propósito:
> la web sale con la Release. Al etiquetar: revisar el borrador como el de la 1.1.2 y publicar; luego `canales.yml`
> sube Chocolatey (avisará: la 1.1.2 sigue en moderación) y winget (sustituye al #491053).

> **PARADA AQUÍ (2026-11-27, tarde): los canales y Linux, hechos; nada pendiente de publicar.** En `main`, para la
> 1.1.3 cuando el cliente la pida: la **lista de Esfinge** entera (pruebas de los `rellenar.py` en `make
> empaquetado`, Homebrew que carga las recetas en un Mac antes de empujar, el marcador del gestor en Windows para
> Chocolatey), **Chocolatey y winget solos al publicar** (`canales.yml`; secretos `CHOCOLATEY_CLAVE` y `WINGET_TOKEN`,
> puestos por el cliente) y **el `.deb` y el `.rpm` descargados dan de alta el repositorio** (ADR 0040; probado con
> los paquetes compilados y actualizando desde la 1.1.2). **winget**: el PR de la 1.1.2
> ([#491053](https://github.com/microsoft/winget-pkgs/pull/491053)) pasó su validación, CLA firmado, espera
> moderador; el de la 1.0.0 cerrado. **Chocolatey**: la 1.1.2 en moderación. Al publicar la 1.1.3: la frase de la web
> y la prueba en la VM de Ubuntu (`siguiente.md`), y el marcador de `choco install` en la VM de Windows. **Aldea**,
> aplazado a otra sesión (deuda). Web: las 48 descripciones ya caben en Google.

> **PARADA AQUÍ (2026-11-27): v1.1.2 PUBLICADA (08:47 UTC).** Retomado tras el reinicio del VPS del 24-nov
> (Claude Code nativo; limpieza de disco: se fueron los navegadores de Playwright de la versión actual, vueltos a
> instalar con `pnpm -C web exec playwright install chromium`). `publicar.yml` (43432352652, el primero con
> `tauri-action` 1.0) había acabado en verde. **Borrador revisado**: 50/50 sumas, 20 copias con nombre fijo (una
> más: el `.app.tar.gz` lleva ya versión, `Apolo_1.1.2_universal.app.tar.gz`), `latest.json` con **18** plataformas
> (las 16 de siempre más `darwin-universal` y `darwin-universal-app`, que la 1.0 añade siempre) y 18/18 firmas, todas
> con URL de descarga de la v1.1.2; procedencia 51/51; binarios 1.1.2; el sol con los bytes de la web (81,7). Web,
> APT, PKGBUILD, cask, registro MCP, enlaces fijos y `latest.json` en 1.1.2. **Chocolatey 1.1.2 subida** (la 1.1.1 se
> aprobó el 18-nov). Después: `astro` 7.4.7 (el PR #15 de Dependabot, con el sí del cliente, como commit propio);
> `cookie` 0.18.3 y `url` 2.5.9 por tres avisos nuevos de RustSec, y `chrono` (sin mantenimiento, vía el SDK de
> MCP) a las excepciones de `deny.toml`; y la nota de Esfinge sobre los canales, en `siguiente.md`. **Comprobado por
> el cliente**: un Apolo 1.1.1 se actualiza solo a la 1.1.2 en su Mac y en Windows, así que `tauri-action` 1.0 va
> bien de punta a punta. Lo siguiente, lo que diga: la lista de Esfinge (`siguiente.md`, Alta), Aldea (deuda) o
> los envíos aplazados (volver a mirarlos antes).

> **PARADA AQUÍ (2026-11-13, ~14:30): la 1.1.2, ETIQUETADA y compilándose; sin revisar ni publicar.** Con el sí
> del cliente («Sí, adelante» a preparar la 1.1.2). Commit `b9ea326` (notas `.github/notas/v1.1.2.md`, versión a
> 1.1.2, medidas con el sol a **81,7** —SVG 6.886, PDF 3.515, EPS 8.653, DXF 42.527 bytes—, capturas de la web y
> del README, la guía de vectorizar revisada el 13, `make limpiar` con `examples/`); `make comprobar` y CI en verde;
> el run `Web` del push (43430470570) **cancelado a propósito** (la web sigue en 1.1.1). Etiqueta `v1.1.2` →
> `publicar.yml` **run 43432352652**, que es **el primero con `tauri-action` 1.0**. Al retomar:
> 1. `gh run view 43432352652 -R webcafeina/Apolo` y `scripts/seguridad-github.sh`. Si `adjuntar` falló, mirar su
>    paso «El latest.json del actualizador» (puede que la 1.0 cambie algo de las URL o de los nombres).
> 2. **Revisar el borrador** como el de la 1.1.1 (en `~/.cache/apolo-revision/`): sumas, copias con nombre fijo
>    (`empaquetado/nombres-fijos.py`; ahora **el `.app.tar.gz` lleva versión**, `Apolo_1.1.2_universal.app.tar.gz`,
>    y tendrá copia fija `Apolo_universal.app.tar.gz`: 20 copias, no 19), las 16 firmas de `latest.json` con
>    `~/.cache/apolo-revision/sesion-2026-10-30/verificar.py`, **que las 16 URL de `latest.json` sean
>    `https://github.com/webcafeina/Apolo/releases/download/v1.1.2/…`** (no de la API ni `untagged-`), procedencia,
>    `--version` de `apolo` y `apolo-mcp`, el sol con la CLI de la Release (los bytes de arriba), y que las notas
>    del borrador sean las de `v1.1.2.md` (la 1.0 reescribe el cuerpo de la Release; «adjuntar» lo pone después).
> 3. Publicar **con el sí del cliente** (`gh release edit v1.1.2 -R webcafeina/Apolo --draft=false --latest`), mirar
>    web, repos, Homebrew, registro MCP y enlaces fijos, y Chocolatey 1.1.2 a mano (si la 1.1.1 ya está aprobada).
> 4. **La prueba de `tauri-action` 1.0**: que un Apolo 1.1.1 del cliente (su Mac, y a poder ser Windows) se
>    actualice solo a la 1.1.2. Apuntarlo en `docs/decisiones` o la deuda de `siguiente.md` («tauri-action 1.0», hecho).

> **2026-11-13, mediodía**: el cliente trajo un logo real (Aldea, `capturas/cliente/`, fuera de git) que se
> vectorizaba como foto. Hecho y subido: la detección pide además **textura** (`054a184`: Aldea de nota 18 a 47,7)
> y **`afinar`** los bordes mal explicados tras los degradados (`b4e8a0f`: banco de 82,55 a 83,50, el sol 81,7).
> Probado y descartado: limpiar manchas pequeñas (ADR 0039). Aldea sigue por debajo de Vectorizer.ai (47 frente a
> 55,4): a la deuda, con lo probado. **Sin versión**: lo publicado sigue siendo la 1.1.1; esto iría en una 1.1.2
> cuando diga el cliente (regenerar entonces medidas y capturas: el sol cambia a 81,7). Después, los envíos
> repasados (`docs/lanzamiento.md`): el cliente lo deja para otro día, **volviendo a mirar el estado primero**.
> **Por la tarde**: el SEO, revisado (`docs/seo.md`: Google 37 de 47 páginas, Bing una sola aunque IndexNow le
> avisa; las descripciones largas, a la deuda). **Rust 1.100** salió el 12-nov y la CI lo estrenó: su clippy marcaba
> un bucle de `cjpeg.rs`, arreglado (`460cffa`, CI en verde); el VPS, ya con la 1.100. **Disco**: con la
> recompilación llegó al 98 %; limpiadas la caché de compilación de Docker y la de npm (89 %). Quedan **54 GB en
> volúmenes de Docker sin usar** (552, de todos los proyectos de la máquina): no tocarlos sin el sí del cliente;
> si los quiere revisar, listarlos antes con nombre, tamaño y fecha. **Lo siguiente**: `tauri-action` 1.0 (una
> versión para ella, con compilación de prueba).

> **2026-11-13, mañana**: Security sin nada nuevo. Chocolatey aprobó la 1.1.0 el 12 y **la 1.1.1 se subió** (en
> moderación; la primera vez el clasificador de permisos la paró y el cliente confirmó que se suba como siempre).
> **La 1.1.1, comprobada por el cliente en su Mac**: se actualizó sola, el sol da 80,7 y los contornos con zoom
> se ven nítidos (ADR 0039). La 1.1.1 queda cerrada. **Lo siguiente**: lo que diga el cliente (en Vectorizar queda
> en la deuda, sobre todo, el degradado en anillos).

> **PARADA AQUÍ (2026-11-12, tarde): v1.1.1 PUBLICADA (17:14 UTC).** Con el sí que dio el cliente por la mañana.
> `publicar.yml` (43226672206) en verde entero (10 compilaciones, adjuntar, 6 humos). Borrador revisado: 50
> ficheros, 49/49 sumas, 19 copias con nombre fijo idénticas, `latest.json` 1.1.1 con 16 plataformas y **16/16
> firmas válidas**, procedencia 50/50, `apolo` y `apolo-mcp` 1.1.1, y el sol con la CLI de la Release da los mismos
> bytes que la web (7.429 / 3.750 / 9.268 / 44.420, nota 80,7). Después: `Web`, `Homebrew` y `Registro MCP` en
> verde; la web en 1.1.1 con la guía en 80,7; APT, PKGBUILD, cask, registro MCP, enlaces fijos y `latest.json`, en
> 1.1.1. Security, sin nada nuevo. **Chocolatey 1.1.1 empaquetada y sin subir**
> (`~/.cache/apolo-revision/choco111/paquete/apolo.1.1.1.nupkg`): la 1.1.0 sigue en «Ready for review» y hasta que la
> aprueben da 403; subirla entonces con el `choco push` de `docs/lanzamiento.md`. winget, a la espera de #463314.
> **Lo siguiente (el cliente lo deja para el 2026-11-13)**: al empezar, `scripts/seguridad-github.sh` y mirar si
> Chocolatey aprobó la 1.1.0 (si sí, subir la 1.1.1 ya empaquetada). Después, **la comprobación guiada del cliente**
> en su Mac: 1) que Apolo se actualice solo a la 1.1.1 (Ajustes dice 1.1.1); 2) en Vectorizar, el sol
> (`pruebas/vector/apolo-plano.png`) da **80,7** (antes 71,3); 3) Contornos con mucho zoom: líneas finas y nodos
> limpios, no a cuadros. Apuntarlo en la ADR 0039 (Verificación: los contornos solo estaban vistos en el navegador).
> Luego, lo que diga (deuda que queda en Vectorizar: los degradados en anillos). La CI de los documentos (`392321b`)
> y Security, en verde y sin nada nuevo al cerrar.

> **PARADA AQUÍ (2026-11-12, ~14:30): la 1.1.1, ETIQUETADA y compilándose; sin revisar ni publicar.** Commit de la
> versión `79bd9f1` (notas `.github/notas/v1.1.1.md`, Cargo.toml y plugin a 1.1.1, medidas con el sol a 80,7,
> capturas de la web y del README de nuevo, guía de vectorizar revisada el 2026-11-12), `make comprobar` entero y
> CI en verde (el run `Web` del push, 43224597586, **cancelado a propósito**: la web en línea sigue en 1.1.0).
> Etiqueta `v1.1.1` empujada → `publicar.yml`, **run 43226672206**, que se dejó corriendo al irse el cliente.
> **El cliente ya dio el sí para publicar** («Publicamos y comprobamos luego»): al retomar, 1) `gh run view
> 43226672206 -R webcafeina/Apolo` (si algo falló, ver qué y relanzar ese trabajo); 2) `scripts/seguridad-github.sh`;
> 3) **revisar el borrador** como el de la 1.1.0 (en `~/.cache/apolo-revision/`, no en /tmp: 50 ficheros, sumas,
> copias con nombre fijo con `empaquetado/nombres-fijos.py`, firmas de `latest.json` con la clave pública de
> `src-tauri/tauri.conf.json` (`~/.cache/apolo-revision/sesion-2026-10-30/verificar.py`), `gh attestation verify`, `--version` de `apolo` y `apolo-mcp`, y `apolo vectorizar`
> del sol con los bytes de `web/src/datos/medidas.json`: 7.429 / 3.750 / 9.268 / 44.420, nota 80,7); 4) publicar
> con `gh release edit v1.1.1 -R webcafeina/Apolo --draft=false --latest`; 5) vigilar `Web`, `Homebrew` y
> `Registro MCP` y mirar web, APT, RPM, PKGBUILD, cask, registro MCP y enlaces fijos; 6) Chocolatey 1.1.1 a mano
> (cuando aprueben la 1.1.0: si no, 403) con `rellenar.py` y la imagen `chocolatey/choco`, como en
> `docs/lanzamiento.md`; 7) **luego, la comprobación del cliente** («comprobamos luego»): que se actualice, y los
> contornos con zoom en su Mac (solo vistos en el navegador). Los documentos de esta parada van en un commit local
> sin subir (subirlo con lo siguiente, tras `make comprobar`).

> **PARADA AQUÍ (2026-11-12, tarde): la 1.1.1, HECHA en `main` y sin publicar** (hasta `c799fdf`; `make comprobar`
> entero). Siete arreglos: los **bordes dobles** de «Trazar bordes» (del 7,3 % al 1,6 %, sin puentes); las **fotos**
> (la detección ya no depende del tamaño: una de 1.280 px pasaba por dibujo, 75 s; y se suavizan antes: la mitad
> de peso, de 2 a 4 veces antes); el **pánico de la CLI** con `| head`; **Ctrl+C en un lote** (temporal y enlace:
> nunca un fichero a medias con el nombre bueno); los **contornos nítidos** con cualquier zoom (en vectorial
> encima); los **JPEG con un comentario** a JPEG XL con pérdida; y el **borde sobre transparente** (el sol, de 71,3
> a 80,7; el banco, de 75,90 a 76,04). Detalle en `docs/sesiones.md` y la deuda. **El día de la 1.1.1** (cuando lo
> diga el cliente), como con la 1.1.0: notas `.github/notas/v1.1.1.md` (es/en); versión a 1.1.1 en `Cargo.toml` y
> en el plugin, `cargo update -w`; `make cli`, `node web/herramientas/medidas.mjs` (**el sol cambia: 80,7 y otro
> peso**, y la web lo cita) y, como el modo Contornos cambió, `make capturas-web` y `node web/herramientas/readme.mjs`;
> `make comprobar`, commit, CI en verde; etiqueta y `publicar.yml`; revisar el borrador; publicar con su sí.
> Pendiente aparte: que el cliente vea en su Mac los contornos con zoom (solo vistos en el navegador).

> **PARADA AQUÍ (2026-11-12, mediodía): la prueba del cliente de la 1.1.0, HECHA y bien.** Guiada: actualización y
> pantalla Vectorizar en su Mac, Windows 11 ARM y Ubuntu, «perfecto»; SVG, EPS y PDF en Affinity, Figma (sin EPS) e
> Inkscape; el DXF de «Trazar bordes» en Inkscape, a escala 1:1 (ADR 0039, Verificación). Falta solo un programa de
> corte de verdad (deuda). **Lo siguiente** (recomendado al cliente, pendiente de su sí): una **1.1.1** con los
> bordes dobles de «Trazar bordes», las fotos que pesan más que el JPEG y el pánico de la CLI con `| head`; los
> degradados en anillos, después y aparte, en el banco.

> **PARADA AQUÍ (2026-11-12, mañana): v1.1.0 PUBLICADA (08:14 UTC), la de vectorizar.** Con el sí del cliente.
> Salieron solos y en verde `Web`, `Homebrew` y `Registro MCP`. Comprobado: la web dice 1.1.0 y sirve las guías
> `/guias/vectorizar-una-imagen/` y `/en/guides/vectorize-an-image/`; APT, RPM, PKGBUILD, el cask de Homebrew y el
> registro oficial de MCP, en 1.1.0; los enlaces fijos y `latest.json` (16 plataformas), en 1.1.0. **Chocolatey
> 1.1.0 subida** (la 1.0.2 se aprobó el 9-nov): en moderación. **winget**: nada que hacer hasta que fusionen
> #463314 (la 1.0.0; validado, sin moderador). Security, sin nada nuevo. **Lo siguiente**: el paso 6, **la prueba
> del cliente** (que su Apolo se actualice; la pantalla Vectorizar en su Mac y en una VM; el SVG, el PDF y el EPS en
> Illustrator o Inkscape y el DXF en su programa de corte), y vigilar Chocolatey. Después, la deuda de la 1.1.x (sol
> en anillos, fotos pesadas, borde sobre transparente, contornos nítidos, bordes dobles).

> **PARADA AQUÍ (2026-11-10, noche): la 1.1.0, en BORRADOR y revisada; falta publicarla con el sí del cliente.**
> Hechos los pasos 1 a 5 de «El día de la 1.1.0» (más abajo): `web-1.1.0` fusionada (`bf71a19`), versión y capturas
> (`fe3b7bd` «Versión 1.1.0: vectorizar»), CI en verde, etiqueta `v1.1.0` y `publicar.yml` (run 42866701463: 10
> compilaciones, adjuntar y 6 humos en verde). El run `Web` del push (42863771592) **se canceló a propósito** para que
> la web no anunciara la 1.1.0 sin instaladores. **Borrador revisado entero**: 50 ficheros, 49/49 sumas, 19 copias con
> nombre fijo idénticas, `latest.json` 1.1.0 con 16 plataformas y **16/16 firmas válidas**, procedencia 50/50,
> `apolo` y `apolo-mcp` dicen 1.1.0, y `apolo vectorizar` del sol da los mismos bytes que cita la web (7.772 / 3.828 /
> 9.837 / 37.972; nota 71,3). Las notas no mencionan los cuadros ni los iconos nuevos (se propuso dejarlos fuera;
> el cliente no ha dicho nada). **Al retomar**: `scripts/seguridad-github.sh`; si el cliente da el sí,
> `gh release edit v1.1.0 -R webcafeina/Apolo --draft=false` (despliega la web por `release: published` y avisa a
> los Apolo instalados). Después: vigilar el run `Web` y mirar la web (guía de vectorizar, 1.1.0, descargas), APT,
> RPM, PKGBUILD, Homebrew, registro MCP y enlaces fijos en 1.1.0; `scripts/seguridad-github.sh`; paso 7
> (`docs/distribucion.md`: Chocolatey a mano, winget…) y paso 6, la prueba del cliente. La galería de iconos
> (claude.ai/artifact/TXPZw3Q2Cixdndaa8dxS7f) **se borró** a petición del cliente. Disco del VPS al 92 %:
> `make limpiar` antes de lo largo.

> **PARADA AQUÍ (2026-11-10, tarde).** Antes de la 1.1.0, las dos mejoras que se eligieron de la deuda, en `main`:
> **el fondo de cuadros** en Vectorizar (el original y el dibujo con su transparencia; la nota, sobre blanco) y
> **los iconos de cada sistema** para la sección y el modo «Contornos», elegidos por el cliente en una galería
> (claude.ai/artifact/TXPZw3Q2Cixdndaa8dxS7f). Detalle en `docs/sesiones.md`. **La interfaz ha cambiado**: el día
> de la 1.1.0, tras fusionar, toca el paso 3 entero (capturas de la web y del README de nuevo).

> **PARADA AQUÍ (2026-11-06, tarde): la navegación de la web, subida.** Bloque «Más de Apolo» en la
> portada, menús Descargar, Usar y Aprender, menú del móvil con el idioma dentro y pie por columnas
> (`web/src/i18n/navegacion.ts`). Detalle en `docs/sesiones.md`. Solo la web, sin versión de Apolo.
>
> **PARADA AQUÍ (2026-11-10, mediodía; se sigue por la tarde).** Vectorizar, fase 2, **los nueve hitos hechos o
> preparados**: del 1 al 7 en `main` (CI en verde hasta `30fd4fc`); la web (8) y la versión (9) en la rama
> `web-1.1.0` (`df26308`), sin publicar. **Al retomar**: la CI de `71cba68` (`make limpiar`) y de los documentos que van
> detrás (`f395a0c` y el siguiente), que se dejaron corriendo, y `scripts/seguridad-github.sh`. Después, lo que diga el cliente: la 1.1.0
> sigue los pasos de más abajo («El día de la 1.1.0»).
>
> **2026-11-10, mañana: vectorizar, fase 2, hitos 1 a 5 de 9 hechos (ADR 0039).** Hito 1 (el motor como
> crate) en `2e11240`; hito 2 (rapidez: 20 s → 1,1 s, igual bit a bit; docs/rendimiento.md) en `e25ec92`; hito
> 3, **SVG, PDF, EPS y DXF** (tres niveles) con tres estilos (rellenar, trazar formas, trazar bordes) en
> `crates/vector/src/` (`exportar`, `pintura`, `pdf`, `eps`, `dxf`, `trazado`), comprobados rasterizando cada
> uno frente al SVG (`tests/formatos.rs`). Plan aprobado: `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md`.
> Hito 4, **núcleo y servicio**: `apolo_nucleo::vector` (`AjusteVector`, `vectorizar` con modo por nota sobre el
> detalle, reducción a 2 Mpx, `exportar`) y `crates/servicio/src/vectores.rs` (último dibujo, generación,
> medir, exportar sin revectorizar; la vista previa por `apolo://vector/<id>` y el servidor de desarrollo).
> Hito 5, **CLI**: `apolo vectorizar` (`crates/cli/src/vectorizar.rs`, `docs/cobertura-vectorizar.md`); el modo
> por nota, de 0,2 a 3 s (docs/rendimiento.md). La **transparencia**, hecha (lo transparente no se dibuja: sin fondo, agujeros
> transparentes). Hito 6, **MCP**: `vectorizar_imagen`, la duodécima
> (catálogo regenerado; humo espera 12). Hito 7, **la pantalla «Vectorizar»** (`frontend/src/vectorizar/`), con
> el modo «Contornos» y sus pruebas e2e; vista en el navegador con el aspecto de cada sistema, **no en la
> ventana de verdad**. Hito 8, **la web, preparada en la rama `web-1.1.0`** (`0b63002`, subida sin publicar): guía «Vectorizar una
> imagen» (es/en) con cifras de `medidas.mjs` (el sol plano: 71,3, PNG de 20 KB → SVG de 8 KB), tarjeta en la
> portada, sección en la CLI, preguntas, `llms.txt`, «doce herramientas» y **todas las capturas de nuevo** (la
> barra lateral tiene la fila Vectorizar). Hito 9, **la versión, preparada** en la misma rama (`df26308`): notas
> `.github/notas/v1.1.0.md` (es/en), README con sus capturas nuevas y la skill del plugin (todo eso anuncia la
> versión: las notas despliegan la web y el plugin se instala desde `main`).
>
> **El día de la 1.1.0** (cuando lo diga el cliente), en este orden: 1) `git merge web-1.1.0` en `main`; 2) la
> versión a 1.1.0 en `Cargo.toml` y en `empaquetado/claude/apolo/.claude-plugin/plugin.json`, y `cargo update
> -w` (como el commit de la 1.0.2, `7af918f`); 3) `make cli` y `node web/herramientas/medidas.mjs` (que ponga
> 1.1.0); como la interfaz cambió la tarde del 2026-11-10 (cuadros e iconos), también `make capturas-web` y `node
> web/herramientas/readme.mjs`; 4) `make comprobar`, commit «Versión 1.1.0: vectorizar», subir y CI en verde;
> 5) etiqueta `v1.1.0` y `publicar.yml`; `scripts/seguridad-github.sh`; 6) **la prueba del cliente**: la pantalla
> en su Mac y en una VM, los ficheros en Illustrator o Inkscape y el DXF en su programa de corte; 7) lo de cada
> versión en `docs/distribucion.md` (Chocolatey, winget…).
> **Decidido con el cliente (2026-11-10)**: la prueba en sus máquinas (la pantalla en su Mac y en una VM;
> los ficheros en Illustrator o Inkscape y el DXF en su programa de corte) **se hace al publicar la 1.1.0**, y la
> web de vectorizar **sale con la 1.1.0**: se prepara en la rama `web-1.1.0` (subir `web/` a `main` la publica) y
> se fusiona ese día. README y web cuentan aún once herramientas. El DXF, validado con ezdxf (sin errores en 240 ficheros; también en la CI).
> **Pendiente del cliente**, antes de la 1.1.0: abrir SVG/PDF/EPS en Illustrator o Inkscape y el DXF en su programa
> de corte o CAD (deuda.md). El EPS se comprueba en la CI frente al PDF, los dos pintados por Ghostscript (aquí no hay). Fotos: deuda (notas
> bajas y SVG de 6 a 9 MB).
>
> **@claude en la portada, resuelto (2026-11-10).** Ya no salía en Contributors ni en la API, pero sí en el
> recuadro de la portada (caché). Soporte de GitHub (cuenta gratuita) solo remitió a la comunidad; se renombró
> `main` a `main-temp` y vuelta, el arreglo de sus hilos (trampas.md), y el cliente confirmó que ya no sale.
>
> **2026-11-09, tarde: vectorizar, fase 1 en marcha (ADR 0038).** Banco en `laboratorio/vectorizar/`
> (fuera de la CI): `cargo run --release` y la galería en `salida/` (artefacto
> claude.ai/artifact/3eqqWdYEAiGoFWnaKzuewQ). Nuestro motor `apolo-poli`, 80,6 de nota frente a 83,1 de
> Vectorizer.ai con la mitad de peso (**81,9** tras síntesis, orden de capas por imagen, suavizado y
> degradados). Los SVG de Vectorizer.ai (suscripción personal del cliente, que mantiene; solo para
> comparar) en `capturas/vectorizar/vectorizer-ai/`. **El cliente aprobó la fase 2** (2026-11-09):
> llevarlo a Apolo (núcleo, CLI, MCP, interfaz; SVG, PDF, EPS, DXF). **Lo siguiente**: su plan.
>
> **2026-11-09**: CI y Security bien; las publicaciones de Álvaro, subidas. **El directorio de Anthropic
> rechazó el plugin** («Needs changes»): solo acepta servidores MCP locales de «Verified organizations», y
> esa verificación no está documentada (ni el chatbot de soporte la conoce). Se pregunta a
> directory@anthropic.com cómo verificar Webcafeína (enviado por el cliente). Un MCP remoto no vale:
> las imágenes saldrían del ordenador. Mientras, el plugin funciona desde nuestro marketplace; no pulsar
> «Check for new commits», que repite el rechazo. @claude sigue en la página del repositorio: borradas
> las 5 ramas viejas de Dependabot (llevaban la firma, como los 14 `refs/pull`, que solo borra GitHub);
> si sigue el 10, soporte de GitHub.
>
> **El lunes 2026-11-09, lo primero**: la CI de la última subida y `scripts/seguridad-github.sh`, que se
> cerró sin verlas; preguntar a Álvaro si subió sus publicaciones (`capturas/cliente/redes/alvaro/`, con la
> lámina 7 ya cambiada) y si ve @claude en la página del repositorio. Luego, lo recomendado: revisar el SEO
> con los datos de Search Console.
>
> **Cerrado esa misma tarde**: ~~el último retoque de la web~~, publicado a las 15:05 por el reintento
> (`b08a26d` se atascó dos veces en Pages; trampas.md) y comprobado en la web real; ~~la CI de la última
> subida~~, en verde; Security, los mismos 7 avisos de Scorecard. Disco al 89 %, sobre todo por otros
> proyectos: los `target` de Apolo pesan 13 GB y borrar `incremental` libera menos de 1.
>
> **(2026-11-06, mediodía): el carrusel de Apolo en redes, programado, y el historial sin
> la firma de Claude (ADR 0037).** Detalle en `docs/sesiones.md` y `docs/lanzamiento.md` («Carrusel»).
> - **Webcafeína**: Instagram, Facebook y LinkedIn (Nacho lo conectó a la marca), programados en
>   Metricool para hoy a las 15:00. **Álvaro** sube los suyos esta tarde, desde
>   `capturas/cliente/redes/alvaro/`.
> - **Sin firma**: 255 commits de `main`, las 36 etiquetas y el tap reescritos, y ni commits ni PR la
>   llevan en adelante (memoria). Releases, enlaces fijos, actualizador y procedencia, comprobados.
>
> **Lo siguiente**:
> 1. ~~Comprobar que Instagram, Facebook y LinkedIn salieron a las 15:00~~: publicadas, y el cliente lo
>    confirmó. ~~Quitar `web/public/redes/`~~: quitada, Metricool guardó su copia.
> 2. **@claude**: la API (`repos/…/contributors`) ya solo lista a `webcafeina`. Falta verlo en la página
>    del repositorio; si sigue ahí en unos días, pedir a GitHub Support que la recalcule.
> 3. **El cliente, pendiente**: subir sus publicaciones; «Check for new commits» en el envío del plugin a Anthropic (han
>    cambiado los hashes); preguntar a Uptodown por qué rechazó la ficha de Windows (mensaje en la
>    conversación, y resumido en `lanzamiento.md`); MacUpdate cuando vuelva su web; enlace de Apolo en
>    las biografías de Instagram.
> 4. Vigilar: el revisor de Anthropic, Chocolatey 1.0.2, winget#463314, los PR y mcp.so#6439.
> 5. Después: revisar el SEO con datos de Search Console (lo recomendado), `tauri-action` 1.0 en una
>    versión propia, el plugin en Windows sin Node, y quitar las aplicaciones OAuth.
> En el VPS, Node 22.23.4 con pnpm 11.20.0 (trampas.md). Commits sin firma. Al empezar: `docs/estado.md`
> y `scripts/seguridad-github.sh`.
>
> **(2026-11-05, mediodía): v1.0.2 PUBLICADA, de mantenimiento.** Detalle en
> `docs/sesiones.md`. Copias con nombre fijo en cada Release (`releases/latest/download/Apolo_universal.dmg`…),
> acciones, npm y Rust al día (menos `tauri-action` 1.0, que va en otra versión), la equivalencia de
> Windows estricta. Borrador revisado entero; web, APT, RPM, PKGBUILD, Homebrew y registro de MCP al
> día solos; Chocolatey 1.0.2 subida (en moderación).
>
> **El cliente la vio actualizar**: saltó el aviso y pasó sus Apolo a la 1.0.2 (2026-11-05).
>
> **Lo siguiente**:
> 1. ~~Que el cliente la vea actualizar~~: hecho.
> 2. **Mañana, el cliente** (guiado): los directorios con enlace directo, a los enlaces fijos
>    (`docs/lanzamiento.md`, «Enlaces fijos»): MacUpdate y Uptodown cuando aprueben sus fichas,
>    Softpedia; y la 1.0.2 donde haya que subirla a mano.
> 3. Vigilar: el revisor de Anthropic (el plugin), Chocolatey 1.0.2, winget#463314, los PR y
>    mcp.so#6439.
> 4. Más adelante: `tauri-action` 1.0 en una versión propia; quitar las aplicaciones OAuth (MCP So,
>    OpenAlternative, Arcade.dev Sign In); el plugin en Windows sin Node.
> En el VPS, Node 22.23.4 (`~/.nvm/versions/node/v22.23.4/bin`) con pnpm 11.20.0 (trampas.md).
> Al empezar: `docs/estado.md` y `scripts/seguridad-github.sh`.
>
> **(2026-11-03, mediodía): el día de Product Hunt; Apolo ya es plugin de Claude y está
> en revisión en el directorio de Anthropic.** Lo de hoy, en `docs/sesiones.md` y
> `docs/lanzamiento.md` («Estado el 2026-11-03»):
> - Chocolatey 1.0.1 subida (en moderación); Homebrew en verde; mcpservers.org y SaaSHub aprobadas;
>   mcprush reclamado; lo del cliente hecho salvo quitar las aplicaciones OAuth de MCP So y
>   OpenAlternative (más adelante).
> - **El plugin** (ADR 0036): `empaquetado/claude/apolo`, instalable ya con
>   `/plugin marketplace add webcafeina/Apolo` y `/plugin install apolo@webcafeina`; visto en el Mac
>   del cliente; enviado a claude.ai/directory/manage. **Smithery, cerrado** (es de Arcade.dev).
> - La página de privacidad, en la web (`/privacidad/`, `/en/privacy/`).
>
> **Lo siguiente**:
> 1. **Product Hunt**: contestar los comentarios que pegue el cliente (hoy, martes 3).
> 2. **El revisor de Anthropic**: mirar el estado en claude.ai/directory/manage › Submissions y el
>    correo de info@. Si pide otro nombre, `apolo-image-optimizer` (nombre visible «Apolo Image
>    Optimizer»; cambia la orden de instalación, los README, la web y las pruebas).
> 3. **Vigilar los envíos** (correo de info@ y `gh pr view`): Chocolatey 1.0.1; winget#463314 (si lo
>    fusionan, la 1.0.1 con komac); Uptodown y MacUpdate (la 1.0.1 cuando aprueben); los PR y
>    mcp.so#6439.
> 4. Opcional: el plugin en la VM de Windows del cliente, también sin Node. Luego, lo de
>    `docs/siguiente.md`.
> Al empezar: `docs/estado.md` y `scripts/seguridad-github.sh`.
>
> ~~**EL LUNES 2026-11-02, en este orden**~~ (hecho el martes 3: arriba) (decidido con el cliente el 2026-10-30 por la noche):
> 1. **Revisar el correo de info@webcafeina.com y el estado de cada servicio** (la lista y lo que
>    se sabía el 30, en `docs/lanzamiento.md`, «Estado por las respuestas»), y **actuar según lo que
>    haya**: Chocolatey 1.0.1 si aprobaron la 1.0.0 (está empaquetada); winget 1.0.1 con komac si
>    fusionaron la 1.0.0; la 1.0.1 en Uptodown y MacUpdate si aprobaron sus fichas; responder lo que
>    pidan los PR (awesome-mcp-servers#17812, open-source-mac-os-apps#1878) y mcp.so#6439.
> 2. **mcprush.com**: añadió Apolo por su cuenta (https://mcprush.com/webcafeina/apolo-mcp) y
>    ofrece reclamarla; decidir con el cliente si se reclama (mi recomendación del 30: no, por
>    ahora) y hacerlo o dejarlo apuntado.
> 3. **Lo que le toca al cliente**, guiado: las seis «Suggest alternative» en AlternativeTo
>    (Squoosh, TinyPNG, ImageOptim, Caesium, XnConvert, FileOptimizer); confirmar que pulsó los
>    correos de verificación (Chocolatey sobre todo, y MacUpdate, SaaSHub, WorkOS/Smithery); si
>    quiere, contestar a Frank de Glama («just the MCP directory») y quitar en GitHub las
>    aplicaciones OAuth de MCP So y OpenAlternative.
> 4. **Seguir con lo que quede de la fase comercial**: el **plugin de Claude con el lanzador de
>    Smithery** (ADR nueva), y lo pendiente de `docs/siguiente.md` (Alta).
> El **martes 3**, Product Hunt a las 9:01 de España: contestar comentarios ese día.
>
> **PARADA AQUÍ (2026-10-30, noche): v1.0.1 PUBLICADA, de seguridad; la fase comercial casi
> cerrada.** Por la tarde:
> - Dependabot publicó tres avisos de `zip` (uno crítico). Con el sí del cliente,
>   `tauri-plugin-updater` 2.14.1 (`zip` 9, `minisign-verify` 0.3) y `apolo-mcpb` a `zip` 9; fuera
>   sus excepciones de `deny.toml` y **las 6 alertas, cerradas** (`d8a79d0`).
> - Repaso de lo desactualizado: **libheif 1.23.7** (14 fallos graves, uno solo de la 1.23.6 que
>   llevábamos) y **libpng 1.6.58** (CVE-2025-64505, 64720, 65018 y CVE-2026-22695); zlib se queda
>   en la 1.3.1 (la 1.3.2 choca con el CMake de libjxl: trampas.md) y aom en la 3.14.1 (la que fija
>   libavif). Más Tauri 2.12.5 y las menores de Rust y npm (`59c9d05`). `make equivalencia`, todo
>   igual byte a byte.
> - Compilación de prueba de `Publicar` en verde con humo; **v1.0.1 publicada a las 18:46 UTC**
>   (`b88847e`) con el borrador revisado: 30 sumas, 16 firmas de `latest.json`, procedencia en los
>   30 ficheros, AVIF 5/5 igual que avifenc. Web, APT, RPM, Homebrew, PKGBUILD y registro de MCP, al
>   día solos. **El cliente actualizó con el aviso en el Mac, Windows y Ubuntu, y Arch por
>   `pacman`**: el actualizador nuevo, visto (falta la AppImage).
> - **Glama**: pasos que bajan siempre la última versión y Auto-Release (se pone al día sola); nota A
>   en las tres y las 11 herramientas.
> - **Chocolatey**: la 1.0.1 está empaquetada, pero `choco push` da 403 mientras la 1.0.0 espera
>   moderación; decidido esperar a que la aprueben.
> - Pedido para la próxima: copias con nombre fijo en cada Release (`docs/siguiente.md`).
>
> **Por la mañana**, todo en `docs/lanzamiento.md`: la CLA de winget firmada; con la cuenta del
> cliente, AlternativeTo, Product Hunt (**martes 3 de noviembre**, 9:01 en España), Glama,
> mcpservers.org, el GitHub MCP Registry, Uptodown (Windows y Mac), SaaSHub, Softpedia, MajorGeeks,
> MacUpdate y la prensa; desde la cuenta de Webcafeína, open-source-mac-os-apps#1878,
> awesome-mac#4070, chatmcp/mcpso#6439 y Chocolatey. Descartados: Awesome-Linux-Software,
> OpenAlternative (50 estrellas), LibHunt y, por ahora, **Smithery** (con el plugin).
>
> **Lo siguiente**: vigilar los envíos; cuando aprueben, **Chocolatey 1.0.1**, la 1.0.1 en
> **Uptodown y MacUpdate** (tienen la 1.0.0; Uptodown deja a sus editores subirla) y **winget** con
> komac; el **martes 3**, Product Hunt; después, **el plugin de Claude con el lanzador de
> Smithery** (ADR nueva). Al empezar: `docs/estado.md` y `scripts/seguridad-github.sh`.
>
> **(2026-10-27, noche): la 1.0.0 publicada; queda cerrar la fase comercial.** Enviados
> (con su sí) awesome-mcp-servers#17812 y winget (microsoft/winget-pkgs#463314). El directorio de
> extensiones de Claude ya no acepta `.mcpb`: se hará **Apolo como *plugin***. Decidido con el
> cliente: **Reddit y Show HN, de momento no**; **AlternativeTo y Product Hunt, mañana, guiado**; e
> **investigar dónde más estar**: hecha, en `docs/distribucion.md`. Lo que queda, en
> `docs/siguiente.md` (Alta). **Mañana, con el cliente**: AlternativeTo y Product Hunt (guiados);
> **la CLA de Microsoft** para que avance el PR de winget (lo decide él: firmarla él en el PR o darme
> el sí; `@microsoft-github-policy-service agree company="Webcafeína"`); **Glama** (ficha y
> Dockerfile, que pide awesome-mcp-servers); y decidir cuáles de los «ya» de `docs/distribucion.md`
> se hacen (catálogos de MCP, Uptodown y demás directorios, listas awesome, prensa, Chocolatey).
> Después, Apolo como *plugin* de Claude. La galería de las guías se borró al cerrar, a petición del
> cliente. Al empezar: `docs/estado.md` y `scripts/seguridad-github.sh`.
>
> **(2026-10-27, noche): v1.0.0 PUBLICADA (18:05 UTC), con la web nueva.** `Publicar` 40546962088
> en verde a la primera (humo incluido). Borrador revisado: 31 ficheros, 30 sumas, 9 firmas,
> `latest.json` 1.0.0 con 16 plataformas y las 16 firmas válidas, **procedencia verificada en los 22
> ficheros** (`publicar.yml@refs/tags/v1.0.0`, commit `13e5cfc`), CLI y `apolo-mcp` 1.0.0, los cinco
> `.mcpb` 1.0.0 sin Squoosh, Windows sin DLL de Visual C++ y manifiesto ARM64 idéntico al de la
> 0.18.3, AVIF 3/3 igual que avifenc 1.4.2, `.deb` y lanzador con la frase nueva, `.dmg` con el fondo
> nuevo. Al publicar: **la web nueva en el aire** (27 rutas bien, cabeceras, CSP, APT, RPM y PKGBUILD
> en 1.0.0; en un navegador, nada de Google antes de aceptar y GTM, gtag y la visita a GA4 después,
> sin violaciones de CSP), **IndexNow 202**, **Apolo en el registro oficial de MCP** y Homebrew al
> día. `gh` de Ubuntu, en la 2.103.3 desde el repositorio oficial (trampas.md). Después de publicar, en un cambio: el `.pyc`
> fuera, `llvm.sh` guardado en `.github/`, los dos avisos de CodeQL, Dependabot en pausa
> (`open-pull-requests-limit: 0`) y `web.yml` otra vez con `push`.
> El cliente envió el sitemap en Search Console y Bing. Página **«Mapa del sitio»**
> (`/mapa-del-sitio/`, `/en/sitemap/`) en vez de un `sitemap.xsl`, porque los navegadores están
> quitando XSLT. **Lo siguiente**: los envíos de `docs/lanzamiento.md`, cada uno con su sí, y la
> primera revisión de `docs/seo.md`.
>
> **(2026-10-27, tarde): S5, copias de seguridad y el cambio de web hechos; lo siguiente, la 1.0.0.**
> - S5 (`503198d`): README con lo que se busca y «Verificar la descarga», plantillas de
>   incidencias, Discussions (activado por el cliente), `mcp.yml` para el registro oficial de MCP al
>   publicar, `docs/lanzamiento.md` (envíos del día de la 1.0.0) y `docs/seo.md`. Bing Webmaster
>   Tools, dado de alta por el cliente. GA4 ya trae el canal «AI Assistant».
> - **Copias de seguridad** (`802ef32`, ADR 0035, `docs/restaurar.md`): claves cifradas en R2 y en
>   el Mac del cliente (la frase, en su Coda; probada por él), copia semanal los domingos a las
>   04:00 y ensayo de restauración el día 1 a las 05:00, con aviso de healthchecks.io.
> - Dependabot: cerrados también el #6 (`zip` 9) y la alerta de `glib` (código sin usar).
> - **F10, el cambio de web**: `sitio/` → `web/`, la web vieja borrada y `web.yml` nuevo, **que solo
>   despliega al publicar una versión** (decisión del cliente). **Tras el lanzamiento, volver a
>   añadirle el `push`** (ADR 0034).
>
> **Justo después de publicar la 1.0.0** (decidido con el cliente, en un solo cambio y sin romper
> nada): (1) quitar del repositorio `pruebas/humo/__pycache__/humo.cpython-314.pyc` y añadir
> `__pycache__` al `.gitignore`; (2) comprobar la suma SHA-256 de `llvm.sh` antes de ejecutarlo en
> `comprobar.yml` y `publicar.yml` (cinco sitios, Scorecard «Pinned-Dependencies»); (3) los dos avisos
> de CodeQL en `scripts/evaluar-mcp.mjs:201` y `web/herramientas/iconos.mjs:14`; (4) pausar las
> propuestas de versión de Dependabot (`open-pull-requests-limit: 0`) y cerrar #12–#14; las de
> seguridad siguen. Y volver a añadir el `push` a `web.yml`.
>
> **Lo siguiente: la 1.0.0.** Versión 1.0.0 en los `Cargo.toml`, `package.json` y
> `tauri.conf.json`; notas bilingües en `.github/notas/v1.0.0.md`, que el cliente revisa antes de
> etiquetar; CI en verde; etiqueta; revisión del borrador de siempre (más la procedencia con
> `gh attestation verify`); y **publicar con su sí**. Al publicar: `web.yml` despliega la web nueva,
> `mcp.yml` publica en el registro de MCP, Homebrew y el AUR como siempre. Después, comprobar la web
> (cabeceras, `apt`, `dnf`, `security.txt`, `llms.txt`), enviar el sitemap en Search Console y Bing,
> y los envíos de `docs/lanzamiento.md`, cada uno con su sí.
>
> **(2026-10-27, mediodía): seguridad y posicionamiento antes de la 1.0.0 (ADR 0034),
> S1 a S4 hechos y subidos; se sigue esta tarde con S5.** Plan aprobado en
> `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md` (arriba el de ahora; el de la fase comercial,
> como anexo). Decidido con el cliente: Cloudflare delante de Pages, sección de guías, comparativas
> que nombran a otras herramientas (Squoosh incluido, **solo ahí**) y **todo antes de la 1.0.0**.
> - **S1, repositorio y CI** (`cedb9cb`): acciones fijadas por commit, permisos mínimos,
>   `persist-credentials: false`, `make seguridad` (zizmor y `cargo deny`, dentro de
>   `make comprobar` y de CI; excepciones en `.github/zizmor.yml` y `deny.toml`), Dependabot,
>   Scorecard, procedencia firmada de la Release (`attest-build-provenance`, **se verá por primera vez
>   con la 1.0.0**: `gh attestation verify`), las claves de firma fuera del código npm
>   (`tauri.publicar.conf.json`), `SECURITY.md` con `info@webcafeina.com`. En GitHub, hecho por el
>   cliente guiado: rulesets en `main` y `v*`, workflows en solo lectura, aviso privado de
>   vulnerabilidades, actualizaciones de seguridad de Dependabot y CodeQL. **Dependabot**: cerrados
>   los PR #1–#5 y #7–#10 hasta después de la 1.0.0 (con su sí); **el #6 (`zip` 9) sigue abierto**
>   para revisarlo aparte (quitaría tres excepciones de `deny.toml`).
> - **S2, la web** (`336911c` y Cloudflare, hecho por el cliente guiado): proxy de Cloudflare en
>   `apolo` con tres reglas solo para ese nombre (SSL Estricto, sin caché en `/apt` `/rpm` `/aur`,
>   siete cabeceras de seguridad), comprobado con `curl` (cabeceras, repositorios, `apt`, GPTBot y
>   ClaudeBot); CSP con hashes de Astro (`security.csp`); notas saneadas; `security.txt`;
>   «Comprobar la descarga» en cada página de descarga. **El 20 de diciembre de 2026, comprobar que
>   GitHub renovó su certificado con el proxy delante** (trampas.md).
> - **S3, SEO técnico** (`bfe87f5`): grafo JSON-LD en cada página, `lastmod`, `llms.txt` y
>   `llms-full.txt`, rastreadores de IA en `robots.txt`, IndexNow en el borrador de `web.yml`,
>   título de la portada con lo que se busca, `.mcpb` apuntando a la web.
> - **S4, contenido** (`aa3635b` y `2b001c2`): seis guías y cuatro comparativas en es y en, con
>   cifras medidas por Apolo (`sitio/herramientas/medidas.mjs` → `src/datos/medidas.json`); el
>   cliente pidió más diseño y se rehicieron con cifras, barras, capturas y tarjetas. Galería:
>   https://claude.ai/artifact/WZ1BcoNiDeTPjYDBcNK88R (capturas en el scratchpad,
>   `revision-s4/`). El cliente: «me vale de momento».
>
> **Lo siguiente (esta tarde), S5**: README es/en (primer párrafo con lo que se busca, enlaces a
> agentes, guías y comparativas, «Verificar la descarga», insignia de Scorecard); con su sí,
> Discussions y plantillas de issues; `server.json` y publicar en el registro oficial de MCP desde CI
> (OIDC, `io.github.webcafeina`); preparar los envíos a directorios (awesome-mcp-servers,
> awesome-tauri, winget, directorio de extensiones de Claude; AlternativeTo y Product Hunt con
> cuenta del cliente; textos de Show HN y Reddit para el día del lanzamiento); en GA4, el grupo de
> canales «IA» (guiado); `docs/seo.md`. Después, F10 (el cambio de web) y la 1.0.0, como dice el
> bloque de abajo.
>
> **(2026-10-26, noche): la web nueva, revisada por el cliente en la galería; mañana,
> guiado paso a paso, lo que necesita de él.** Todo subido: `f704677` (el aviso de cookies, tarjeta
> de 360 px abajo a la izquierda en pantallas de 1000 px o más, para no tapar el botón de descarga)
> y `9dbdadf` (el aviso con texto genérico, «Esta web usa cookies», a petición del cliente: no
> quiere que diga para qué se mide; el detalle se queda en la política). `make comprobar` y
> `make web-e2e` en verde en local; `Comprobar` de CI en verde con `f704677` (comprobar, e2e con
> `web-e2e` por primera vez en CI, y equivalencia). **Comprobar al empezar** cómo acabó el último
> `Comprobar` de `main` (`gh run list --workflow comprobar.yml --limit 1`): las de `9dbdadf` y de
> los documentos se cancelan al subir el siguiente commit, y la última prueba todo junto. La galería de revisión (artefacto) se borró al cerrar, a
> petición del cliente; sus capturas y su página siguen en el scratchpad de la sesión
> (`revision/`), por si hace falta rehacerla. **Lo siguiente, mañana, guiando al cliente paso a paso** (lo pidió así):
> **Hecho el 2026-10-27 por la mañana (los puntos 1 a 3): lo siguiente es F10 y la 1.0.0.**
>
> 1. **GTM y GA4 — hecho el 2026-10-27, guiando al cliente:**
>    - **GA4**: cuenta propia «Apolo», propiedad «Apolo», flujo web «Apolo web», ID de medición
>      **`G-H6S6RHHPY7`**; descargas de archivos de la medición mejorada, apagadas; retención 14
>      meses; señales de Google apagadas; evento clave `descarga_apolo` (con código). Las siete
>      dimensiones personalizadas de ámbito Evento (`sistema`, `arquitectura`, `formato`, `origen`,
>      `comando`, `vista`, `idioma`), **pendientes**: el botón no salía; si no aparece, crearlas
>      cuando lleguen datos, antes de publicar la web. **Hechas** el 2026-10-27 (en la cuenta nueva
>      sí salía el botón). La primera propiedad (`G-P80X9XC6Z2`) se creó por error en la cuenta de
>      otro cliente (Sierra de Montánchez): borrada (solo la propiedad).
>    - **Search Console, hecho**: propiedad de dominio `webcafeina.com` (verificada con la
>      verificación automática de Cloudflare: un TXT en la raíz; `apolo` es un CNAME y no admite
>      TXT) y propiedad de prefijo `https://apolo.webcafeina.com/`, vinculada al flujo «Apolo web»
>      de GA4 (la colección de Search Console ya estaba publicada). El sitemap, tras la 1.0.0.
>    - **GTM**: cuenta propia «Apolo», contenedor `apolo.webcafeina.com`, **`GTM-KJ4MVVRP`**, ya
>      guardado como variable `GTM_ID` del repositorio (con el sí del cliente). Etiqueta de Google
>      `Google Analytics · Apolo` (Initialization - All Pages, sin consentimiento adicional);
>      siete variables de capa de datos; activador `Eventos de Apolo` (evento personalizado con la
>      expresión `^(descarga_apolo|copiar_comando|cambiar_vista|cambiar_idioma|clic_webcafeina)$`);
>      etiqueta `GA4 · Eventos de Apolo` (evento `{{Event}}` con los siete parámetros). Publicado
>      como «Apolo 1» con el ID viejo y, el mismo día, la versión con las dos etiquetas en
>      `G-H6S6RHHPY7`, **publicada**. Se comprueba en Tiempo real de GA4 cuando la web nueva esté en el aire.
>
>    Lo que decía el plan: que cree la propiedad de GA4 de Apolo (flujo web para apolo.webcafeina.com), el
>    contenedor web de GTM, y dentro la etiqueta de Google (el ID `G-…`) que se dispare con
>    «Consent Initialization»/todas las páginas, respetando el consentimiento (`analytics_storage`);
>    sin activar el `file_download` de la medición mejorada, o las descargas se cuentan dos veces
>    (ya contamos `descarga_apolo`). Me pasa el ID `GTM-…` y lo pongo como variable `GTM_ID` del
>    repositorio (`gh variable set GTM_ID`, con su sí). Opcional: eventos de GA4 para
>    `descarga_apolo`, `copiar_comando`, `cambiar_vista`, `cambiar_idioma` y `clic_webcafeina`.
> 2. **Search Console**: propiedad de dominio o de prefijo para `apolo.webcafeina.com`, y el
>    registro TXT en Cloudflare (lo pone él). El sitemap se envía después de la 1.0.0.
> 3. **El repositorio, hecho el 2026-10-27** con su sí: descripción «Imágenes más ligeras, igual de
>    buenas. Optimizador de imágenes gratuito y libre…», homepage https://apolo.webcafeina.com,
>    topics sin `squoosh` y con `image-optimizer`, `image-compression`, `cli`, `mcp`, `macos`,
>    `windows` y `linux`; la imagen social (`apolo-es.png`) la subió el cliente. Lo que decía el
>    plan: su sí a `gh repo edit` (descripción en español, homepage
>    https://apolo.webcafeina.com, topics sin `squoosh`: la lista está en el plan) y que suba la
>    imagen social en Settings › Social preview: sirve `sitio/public/social/apolo-es.png` (1200×630;
>    GitHub pide al menos 640×320 y recomienda 1280×640), o se genera una a 1280×640 si la quiere.
> 4. Después, F10 (abajo) y la 1.0.0 con su sí.
>
> **(2026-10-26, tarde): la web nueva, terminada en `sitio/` (F1 a F9) y lista para
> que la revise el cliente.** Todo subido (ver sesiones.md). Hecho: la portada (estilo Apple,
> comparador y vídeo), las imágenes definitivas (capturas de las 4 vistas en 2 idiomas, AVIF y WebP,
> y 8 vídeos), las páginas (descarga por sistema, preguntas, novedades, CLI, agentes, cookies, 404),
> SEO, GTM con el aviso de cookies (Consent Mode v2 básico), README nuevo con sus imágenes, y las
> pruebas: `make web` (34 de vitest) y `make web-e2e` (34 de Playwright con axe, también en CI).
> **Lo siguiente**:
> 1. Que el cliente revise la web terminada (galería o compilación local; la web publicada sigue
>    siendo la vieja).
> 2. Del cliente: el ID de GTM (variable `GTM_ID` del repositorio) con su GA4, el registro DNS de
>    Search Console en Cloudflare, el sí a `gh repo edit` (descripción en español, homepage, topics
>    sin `squoosh`) y subir la imagen social del repositorio en Settings.
> 3. F10, el cambio: borrar el `web/` estático y `git mv sitio web`; `RUTA_WEB`/`RUTA_SITIO` en
>    `crates/tema/src/tokens.rs` (y quitar `web/tokens.css`), Makefile (`web`, `web-e2e`,
>    `capturas-sitio`, `video-sitio` → rutas `web/`; quitar el viejo `capturas-web`),
>    `comprobar.yml`, `publico.test.ts`, `CLAUDE.md`; y el `web.yml` nuevo, ya escrito en
>    `.github/web-nuevo.yml` (fuera de `workflows/`, no se ejecuta: compila con Astro desde `main`, datos de la Release,
>    paquetes en `web/dist`, comprueba los enlaces). Justo después, **la 1.0.0** con su revisión del
>    borrador de siempre.
>
> **(2026-10-26, mediodía): empieza la fase comercial, antes de la 1.0.0.** Plan
> aprobado por el cliente en `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md` (léelo entero:
> tiene todas sus decisiones de cinco rondas de preguntas). En resumen: web nueva en **Astro**
> estático, construida en `sitio/` sin desplegar y cambiada por `web/` al final; detección de
> sistema con selector de distribución en Linux; capturas y tarjetas de descarga por sistema; ESP /
> ENG; páginas de descarga por sistema, preguntas, novedades, CLI y agentes; SEO completo; GTM con
> banner propio y Consent Mode v2 básico (GA4 propio, ID pendiente del cliente); frase nueva
> «Imágenes más ligeras, igual de buenas»; Squoosh fuera de todo lo público; README comercial; la
> **1.0.0 sale con la web**. Fases F1 (prototipo con 3 estilos × 4 portadas, para que elija) a F10.
> **El cliente eligió el estilo Apple y la portada «las dos»** (comparador arriba, vídeo debajo). **F2
> hecha** (Squoosh fuera de la app y los paquetes, `publico.test.ts`, `?fondo=transparente`, ADR
> 0033). **F3 hecha**: Astro 7.3.8 en `sitio/` (sin sharp; licencias revisadas, todas permisivas),
> `css_web()` en crates/tema con `sitio/src/estilos/tokens.css`, `release.ts` (los 19 ficheros, la
> compilación falla si falta uno), `plataforma.ts` con su tabla de navegadores, `rutas.ts`, y `make
> web` dentro de `make comprobar` (y de CI). **Lo siguiente: F4, los componentes** (cabecera con ESP /
> ENG, comparador, marcos, tarjetas de descarga, banner), con el estilo Apple del prototipo. El
> prototipo (F1, artefacto borrado al cerrar la sesión) (3 estilos × 4 portadas, «Ver en» con las 4 vistas,
> tarjetas de descarga con selector de distribución, ESP/ENG, banner de cookies). Ficheros en el
> scratchpad de la sesión (`prototipo/`), con el guion del borrador del vídeo (`zz-video.spec.ts`).
> Foto del comparador: máscara de oro de Micenas, de Jebulon (CC0, Wikimedia Commons); a 1600 px y
> nota 80, PNG 3,3 MB → AVIF 378 KB (−88,5 %). El disco se llenó otra vez: `target/debug/deps` tenía 43 GB de compilaciones
> viejas (deuda.md).
>
> **(2026-10-26, 10:02 UTC): v0.18.3 publicada, macOS en el idioma de Apolo.**
> `Publicar` 40297208352 en verde a la primera (la primera compilación de `menu_macos.rs`). Borrador
> revisado: 31 ficheros, 30 sumas, 9 firmas, `latest.json` con 16 plataformas, CLI, `apolo-mcp` y
> los cinco `.mcpb` en 0.18.3, sin DLL de Visual C++, manifiesto ARM64 con UTF-8, AVIF 3/3, `.deb`
> con «Webcafeína», `.rpm` con `digests signatures OK`, y el `.app` con `es.lproj`, `en.lproj` y
> `CFBundleLocalizations` (es, en) en su `Info.plist`. **El cliente la vio en su Mac: «Todo
> perfecto»** (el menú de arriba y el diálogo de abrir, en español). **Lo siguiente**: la 1.0.0,
> cuando lo diga el cliente.
>
> **(2026-10-26, mañana): sin prueba guiada final, y macOS en el idioma de Apolo.** El
> cliente descarta la prueba guiada final (ADR 0024): lo que salga, con revisiones puntuales y el
> uso; el MCP en Windows y Linux, Cursor y VS Code, también con el uso. Vio en su Mac el menú de
> arriba y el diálogo de abrir de Finder en inglés: arreglado **sin versión y sin ver en un Mac**
> (`src-tauri/src/menu_macos.rs`, `src-tauri/Info.plist`, `empaquetado/macos/*.lproj`; trampas.md).
> El AUR sigue con el registro cerrado (deuda.md). Deuda obsoleta puesta al día. **Lo siguiente**:
> una versión con el arreglo de macOS para que lo vea, y la 1.0.0 cuando lo diga.
>
> **(2026-10-26, 07:51 UTC): v0.18.2 publicada.** `Publicar` 40118422741 acabó en
> verde en todo, macOS incluido (la primera compilación del cambio de `ventana_macos.rs`). Borrador
> revisado: 31 ficheros, 30 sumas, 9 firmas, `latest.json` con 16 plataformas, CLI, `apolo-mcp` y
> los cinco `.mcpb` en 0.18.2, sin DLL de Visual C++, manifiesto ARM64 con UTF-8, AVIF 3/3, `.deb`
> con «Webcafeína», `.rpm` con `digests signatures OK`. **El cliente la vio actualizada: «Todo
> perfecto»** (la barra lateral de macOS con el material de barra lateral, los iconos en el oro
> nuevo, la bienvenida de Windows). **Lo siguiente**: la prueba guiada final y la 1.0.0.
>
> **(2026-10-24, noche): v0.18.2 etiquetada, sin publicar.** El
> cliente la pidió como versión, para verla actualizando. Etiqueta `v0.18.2` en `bf7f06b`
> (Comprobar en verde); `Publicar` **40118422741** lanzado y sin esperar: al cerrar iban bien Linux,
> Windows x64, las CLI y la CLI de macOS, y seguían compilando `macos-universal` y `windows-arm64`.
> **Es la primera compilación de macOS con el cambio de `ventana_macos.rs`**: Comprobar solo compila
> en Linux, así que si `macos-universal` falló, el fallo está ahí (`AnyClass::get(c"NSGlassEffectView")`,
> imports de `window_vibrancy`); arreglarlo, borrar el borrador y la etiqueta
> (`gh release delete v0.18.2 --yes && git push --delete origin v0.18.2 && git tag -d v0.18.2`) y
> volver a etiquetar. Qué lleva la 0.18.2:
> - macOS: la ventana con `NSVisualEffectMaterial::Sidebar` en todas las versiones, en vez de
>   `NSGlassEffectView` en macOS 26+ (dejaba pasar mucho más que Finder: `#8c8fa0` frente a
>   `#e7e7ea` sobre una terminal oscura, medido en la captura del cliente
>   `capturas/cliente/Captura de pantalla 2026-10-24 a las 19.09.10.png`); el vidrio de los
>   controles sigue desde macOS 26;
> - macOS claro: los iconos de la barra lateral en `--oro-lateral` `#d99a00`, elegido por el cliente;
> - Windows: la bienvenida del Estudio, centrada como Lotes, Presets y Ajustes.
>
> **Lo siguiente, el lunes**:
> 1. Ver cómo acabó `Publicar` 40118422741 (`gh run view 40118422741`).
> 2. Si está en verde, revisar el borrador como siempre (sumas, firmas, `latest.json`, versiones,
>    DLL, manifiesto, AVIF, `.deb`, `.rpm`) y publicarlo: **el cliente ya pidió publicarla**.
> 3. Que la vea en su Mac junto a Finder. Si la barra lateral sigue más transparente, el plan B es
>    un velo claro encima de la barra lateral (sistema-macos.css), ajustado hasta quedar como Finder.
> 4. Después, la prueba guiada final y la 1.0.0.
>
> **(2026-10-24, 16:44 UTC): v0.18.1 publicada**, con los tres arreglos de la prueba de
> la v0.18.0. `Publicar` 40110006183 en verde a la primera, humo incluido (Arch también). Borrador
> revisado: 31 ficheros, 30 sumas, 9 firmas, `latest.json` con 16 plataformas, CLI, `apolo-mcp` y
> los cinco `.mcpb` en 0.18.1, sin DLL de Visual C++, manifiesto ARM64 con UTF-8, AVIF 3/3, `.deb`
> con «Webcafeína», `.rpm` con `digests signatures OK`. Todos los sistemas probados por el cliente,
> Arch incluido. **Lo siguiente**: la prueba guiada final y la 1.0.0. Cuando el AUR reabra, el
> cliente crea la cuenta y `gh workflow enable aur.yml`.
>
> **(2026-10-24, tarde): la v0.18.0, probada por el cliente actualizando** en el Mac,
> Windows ARM, Ubuntu, Kubuntu y Fedora KDE: «todo perfecto», salvo tres cosas ya arregladas en
> `main`, **sin versión**: «Partir de» dice el preset guardado aplicado; el panel de Windows, de 320
> a 240; Lotes, Presets y Ajustes centrados en Windows. **Lo siguiente**: que el cliente diga si se
> publican (como 0.18.1); luego la prueba guiada final y la 1.0.0. **Arch, probado**: la v0.18.0
> con el PKGBUILD en una máquina virtual de Arch Linux ARM (VMPal, KDE), «todo parece correcto».
>
> **(2026-10-24, 12:01 UTC): v0.18.0 publicada, Recortar y Redimensionar sobre la
> imagen** (ADR 0032). El cliente prefirió probarla actualizando desde el aviso en vez de con la
> compilación de prueba (40086447019, en verde). `Publicar` 40090110022 en verde a la primera, humo
> incluido. Borrador revisado: 31 ficheros, 30 sumas, 9 firmas, `latest.json` con 16 plataformas,
> CLI, `apolo-mcp` y los cinco `.mcpb` en 0.18.0, sin DLL de Visual C++, manifiesto ARM64 bien,
> AVIF 3/3, `.deb` con «Webcafeína», `.rpm` con `digests signatures OK`. Web (tarjeta y `apolo lote
> --lado-mayor 1920`), APT, RPM, PKGBUILD y Homebrew en 0.18.0. **Lo siguiente**: que el cliente la
> pruebe actualizando (Mac, Windows ARM, Ubuntu, Kubuntu o Fedora KDE): la barra, la ventanita con
> ratón, teclado y trackpad, el recorte, los dos lados, los presets y Lotes con tamaño; arreglar lo
> que salga. Luego la prueba guiada final y la 1.0.0. El disco del VPS se llenó compilando:
> `rm -rf target/debug/incremental` libera 14 GB.
>
> **(2026-10-24): v0.18.0 hecha y con la galería aprobada.** El cliente vio la galería
> (https://claude.ai/artifact/74j6quMT3n3XCiUHpM3VrC): «todo perfecto». Al sacarla se arreglaron
> dos cosas (`9881eac`): los botones de la ventanita salían planos (las reglas de la barra los
> alcanzaban) y en Lotes se abría cortada (trampas.md). ADR 0032, matices en la 0020 y la 0023.
> Todo subido, `make comprobar` y e2e (147) en verde. **Lo siguiente**: que el cliente pruebe la
> compilación de prueba en sus máquinas (Mac, Windows ARM, Ubuntu, Kubuntu o Fedora KDE): la barra,
> la ventanita con ratón, teclado y trackpad, el recorte, Lotes con tamaño. Después, con su sí, la
> v0.18.0: versión, notas bilingües, **la web y el README** (las tarjetas de «Recortar,
> redimensionar…» y el ejemplo de `apolo lote --lado-mayor 1920`; no antes, que `web/` se despliega
> solo), CI, etiqueta, revisión del borrador y publicar. Luego la prueba guiada final y la 1.0.0.
>
> **(2026-10-23, tarde): v0.18.0 hecha en el código hasta la fase 4 de 5.** Plan aprobado por el cliente en
> `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md` (léelo: tiene todas sus decisiones). Hecho
> y con `make comprobar` y el e2e entero (147) en verde, en dos commits **sin subir todavía**
> (`8a09658` núcleo, MCP y CLI; `d3a9b2e` interfaz):
> - núcleo: `Medida` (medidas, `LadoMayor`, `Porcentaje`) en `Redimension`, guardada plana con
>   `modo` (los presets de antes se leen igual); `Proceso::efectivo` y `salida::efectivo` (una
>   redimensión o un recorte que no cambian nada ya no cuestan la orden equivalente); `lote::ejecutar`
>   nunca recorta;
> - MCP: `lado_mayor` y `porcentaje` (errores `tamano_doble`, `porcentaje_fuera`), `guardar_preset`
>   rechaza `recorte`, `empezar_lote` ya no lo tiene; catálogo regenerado; dos escenarios de
>   evaluación (`o-lado-mayor`, `o-porcentaje`), **sin correr** `make evaluar-mcp` (gasta: pedir el sí);
> - CLI: `apolo lote --lado-mayor/--porcentaje`;
> - interfaz: `BarraImagen.tsx` bajo la cabecera del Estudio (Recortar; Redimensionar con la
>   ventanita de `VentanaTamano.tsx` sobre `Emergente.tsx`), `tamano.ts` (+ test), recorte y tamaño
>   comunes a los dos lados (`comun` en Estudio.tsx), presets con tamaño y sin recorte, «Tamaño» en
>   Lotes; fuera del panel; el aspecto de cada sistema (CSS e iconos Fluent, Yaru y Breeze).
>
> **Lo siguiente**: (1) fase 5 de la galería: capturas nuevas de `capturas.spec.ts` («redimensionar»,
> «recorte», «lotes con tamaño») en los cinco aspectos con `CAPTURAS=1 … pnpm -C frontend exec
> playwright test capturas -g "redimensionar|recorte|lotes con tama"` (las variables de cada sistema,
> en el Makefile: `capturas-windows`, `-macos`, `-linux`, `-kde`), y un artefacto de galería para el
> cliente; (2) escribir la **ADR 0032** «Recortar y redimensionar, sobre la imagen y comunes a la
> imagen», su línea en decisiones.md, los matices de las ADR 0020 y 0023, y la trampa de WKWebView
> sin `popover`; (3) `make comprobar`, subir y CI; compilación de prueba (`publicar.yml` a mano) para
> sus máquinas; (4) v0.18.0 solo con su sí; luego la prueba guiada final y la 1.0.0.
>
> **(2026-10-23): v0.17.0 publicada (11:26 UTC), KDE con Breeze** (ADR 0031). El
> cliente la vio «perfecto» en **Kubuntu ARM** (compilación de prueba 39919081725, tras arreglar el
> icono de la barra lateral, Diferencias y el grupo de modos) y en **Fedora KDE ARM** (el rpm de la
> misma). De Fedora salieron dos cosas, arregladas en `d3fbcc9`: Agentes de IA en KDE va en
> tarjetas (no en el formulario de Ajustes) y, en todo Linux, un nombre de archivo largo se corta
> en la cabecera del Estudio (trampas.md). También arregla tres iconos de Yaru rotos desde la
> v0.15.0. `Publicar` 39941359700 en verde a la primera, humo incluido. Borrador revisado: 31
> ficheros, 30 sumas, 9 firmas, `latest.json` con 16 plataformas, CLI, `apolo-mcp` y los cinco
> `.mcpb` en 0.17.0, manifiesto ARM64 (ASCII, XML, UTF-8), sin DLL de Visual C++, AVIF 3/3, `.deb`
> con Maintainer «Webcafeína», los `.rpm` con `digests signatures OK` en el humo de Fedora. Publicada;
> `latest.json` público, Homebrew, APT, RPM y PKGBUILD en 0.17.0. **Lo siguiente**: la **prueba
> guiada final** (todas las pantallas en los cuatro sistemas, actualizando desde el aviso) y la
> **1.0.0**, con el sí del cliente. **El AUR sigue con el registro cerrado**: cuando abra, el
> cliente crea la cuenta, `gh workflow enable aur.yml` y se lanza con la versión publicada; la web y
> el README vuelven a `yay -S apolo-bin`.
>
> **(2026-10-22, noche): v0.17.0, KDE con Breeze (ADR 0031), hecha en el código y
> pendiente de verla en Kubuntu.** El cliente eligió sobre la galería
> (https://claude.ai/artifact/AGwN7QZdye1UBGJa8bKkDR) la **barra de Apolo también en KDE** (sin la de
> KWin, con el marco de Breeze: `MARCO_KDE`, radio 5) y el **botón principal relleno de oro**.
> Hecho (`fc1cfc5`, `efc93e1`, subidos; `make comprobar`, e2e 121 y `Comprobar` de CI en verde):
> `escritorio()` en `ventana_linux.rs` (`gnome`/`kde`/`otro`) → `data-escritorio`; paletas
> `kde_claro`/`kde_oscuro` (10 en total); `sistema-kde.css`; `iconos-breeze.ts` (LGPL-3.0,
> generados con `~/.cache/apolo-revision/breeze.py` desde `~/.cache/kde-ref/`); `kde.spec.ts`;
> `make capturas-kde`. **Compilación de prueba 39847459084 en verde** (humo incluido). **Lo
> siguiente**: el cliente la prueba mañana en **Kubuntu ARM** (`kubuntu-desktop` sobre un clon de su
> Ubuntu 26.10, sesión Plasma; `apolo-linux-arm64` → `sudo apt install ./Apolo_0.16.0_arm64.deb`):
> la ventana sin barra con sombra y radio 5, arrastrar, doble clic, redimensionar, los botones de
> Breeze en su lado, todas las pantallas en claro y oscuro, Ajustes en formulario, Noto Sans, y si
> salen los huecos al repintar. Después Fedora KDE (rpm), arreglos, y la v0.17.0 (versión, notas
> bilingües, CI, etiqueta, revisión del borrador de siempre, publicar con su sí). Luego la prueba
> guiada final y la 1.0.0. **El AUR sigue con el registro cerrado** (`aur.yml` desactivado). **Para
> revisar borradores**: bajarlos a `~/.cache/apolo-revision/` y el `7zz` está en
> `~/.cache/apolo-revision/tool/7zz` (el scratchpad de `/tmp` se llena: cuota).
>
> **v0.16.0 publicada (2026-10-22, 19:03 UTC), Linux más allá de Debian** (ADR 0030): `.rpm`
> firmado con GPG (Fedora, openSUSE) que se actualiza desde la banda, repositorios APT y RPM firmados
> en apolo.webcafeina.com (`/apt`, `/rpm`, solo la última versión, montados por `web.yml` al
> publicar) y el PKGBUILD de `apolo-bin` en `/aur/PKGBUILD` (**el AUR tiene cerrado el registro**:
> `aur.yml` desactivado hasta que el cliente tenga cuenta; deuda.md). Clave GPG nueva en
> `~/.config/apolo/claves/` (`paquetes.*`, `gpg/`) y la SSH del AUR (`aur.key`); secretos
> `PAQUETES_GPG_CLAVE`, `PAQUETES_GPG_FRASE`, `AUR_CLAVE`. **No se borran ni se escriben en el chat.**
> Compilación de prueba 39816771619 vista «perfecto» en la Fedora ARM (GNOME) del cliente, sin los
> huecos de la VM de Ubuntu. Borrador revisado: 31 ficheros, 30 sumas, 9 firmas, `latest.json` con
> **16** plataformas (las `-rpm`), versiones y `.mcpb` en 0.16.0, manifiesto ARM64, sin DLL, AVIF
> 3/3, los dos `.rpm` con firma, humo de Fedora (amd64 y arm64) y Arch en verde. Publicada; web
> (repositorio RPM con `repomd.xml.asc` válido, APT y PKGBUILD en 0.16.0) y tap de Homebrew al día.
> **Lo siguiente**: que el cliente vea en su Fedora la actualización del rpm desde la banda (con la
> siguiente versión, o reinstalando la 0.15.0 de prueba) y el repositorio dnf; luego la **fase B,
> KDE con Breeze (v0.17.0)** del plan aprobado (`~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md`):
> el cliente probará primero en **Kubuntu** (`kubuntu-desktop` sobre su Ubuntu ARM) y después en
> **Fedora KDE**; la barra en KDE se decide sobre capturas. Después, la prueba guiada final y la 1.0.0.
>
> **v0.15.0 publicada (2026-10-22, 14:59 UTC)**, Linux con Ubuntu 26.10 (ADR 0029), con el
> interruptor de macOS con su burbuja y «Webcafeína» como editor. `publicar.yml` 39778214906 en
> verde a la primera (humo incluido). Borrador revisado como siempre: 27 ficheros, 26 sumas, 7
> firmas, `latest.json` con 14 plataformas, CLI y `apolo-mcp` en 0.15.0, los cinco `.mcpb` en
> 0.15.0, manifiesto de `apolo-app.exe` ARM64 válido, en ASCII y con UTF-8, sin DLL de Visual C++,
> AVIF 3/3; «Webcafeína» en los dos `apolo-app.exe`; el `.deb` arm64 con Maintainer «Webcafeína»,
> la descripción en español ASCII, el lanzador y el `metainfo.xml`. `latest.json` público en 0.15.0
> y el tap de Homebrew actualizado (fórmula y cask). **Lo siguiente**: que el cliente actualice desde
> el aviso en el Mac (el interruptor con su burbuja), en Windows (el editor) y en Ubuntu; luego la
> prueba guiada final y la 1.0.0.
>
> **Los huecos al repintar en la máquina virtual de Linux no son nuestros** (`6908b55`): salen
> también con la primera compilación de prueba (gris oscuro) y sin marco, y no los quitan ni CPU,
> ni sin composición, ni sin DMA-BUF. El marco se queda; fuera el pintado por CPU; en trampas.md,
> deuda.md y la ADR 0029. Falta verlo en un Linux de verdad.
>
> **v0.15.0, Linux con Ubuntu 26.10 (2026-10-22)** (ADR 0029). Hecho y revisado con el
> cliente en capturas: libadwaita 1.10 con Yaru medidos en su código, barra lateral adaptativa,
> listas en tarjeta, controles de 34 con Ubuntu Sans 11 pt, iconos de Yaru; eligió la **barra
> propia como GNOME** (`ventana_linux.rs`: sin barra del sistema solo en GNOME, botones de la
> ventana en el lado de `gtk-decoration-layout`). Van también dos arreglos: el interruptor de
> macOS con su botón propio y la burbuja de vidrio, y «Webcafeína» como editor (`publisher`).
> `make comprobar` y e2e (107) en verde; **`ventana_linux.rs` lo compila CI** (aquí no hay GTK).
> **Lo siguiente**: CI y una compilación de prueba (`publicar.yml` a mano) para la **prueba guiada en
> la máquina virtual Ubuntu 26.10 ARM64**: la ventana sin barra del sistema, los botones, arrastrar,
> doble clic, redimensionar, la barra lateral, todas las pantallas, claro y oscuro, el editor en
> `dpkg -I`. Después, la v0.15.0 con su sí (en el Mac, el interruptor con su burbuja); luego la
> prueba guiada final y la 1.0.0.
>
> **macOS con Golden Gate: v0.14.0 y v0.14.1 publicadas el 2026-10-21 y vistas bien en el Mac del
> cliente** (ADR 0028). Hecho y revisado con el
> cliente en capturas («está perfecto como está ahora»; iconos de la barra lateral en oro): el
> diseño de macOS 27 medido en el kit oficial de Apple (Figma), con la barra lateral de borde a
> borde que se oculta, la barra de herramientas unificada con cápsulas de vidrio, controles de 24,
> filas agrupadas y la burbuja de vidrio al pulsar. `ventana_macos.rs` pone Liquid Glass (o el
> material de siempre) y los semáforos van en `trafficLightPosition`. `make comprobar` y e2e en
> verde; clippy para Apple silicon. **Nada visto aún en un Mac.**
> **Publicada la v0.14.1 (2026-10-21, 20:12 UTC)**, lo que salió de ver la v0.14.0 en el Mac del
> cliente (macOS 27): la barra lateral en el tamaño grande, el interruptor como píldora, el selector
> que no bota y cuya selección se desliza, y **el vidrio del sistema en los controles** con la
> propiedad privada de WebKit `-apple-visual-effect` (ADR 0028, matiz). Borrador revisado como
> siempre (27 ficheros, sumas, 7 firmas, `latest.json` con 14 plataformas, versiones y `.mcpb` en
> 0.14.1, manifiesto ARM64, sin DLL de Visual C++, AVIF 3/3); tap actualizado. La v0.14.0 se
> publicó a las 18:40 UTC.
> **Vista en el Mac del cliente (macOS 27): «todo perfecto»**, con el vidrio del sistema y los
> semáforos en su sitio. Solo un saltito del botón del interruptor al pulsarlo, apuntado en la deuda
> para la siguiente mejora.
> **Lo siguiente**: la prueba guiada final (Mac, Windows ARM, Ubuntu ARM) y la 1.0.0.
>
> **v0.13.0, Windows con Fluent (2026-10-21), en curso** (ADR 0027). Hecho y revisado con el
> cliente en capturas («ahora está perfecto»): en Windows, la paleta, la escala, los controles y
> los iconos de WinUI con el oro de Apolo, y la estructura de una aplicación de WinUI (barra de
> título propia de 48 px con ☰, panel de navegación plegable que abre plegado, capa del contenido,
> SettingsCards, InfoBar). La ventana sin marco y con Mica se crea desde código
> (`src-tauri/src/ventana_windows.rs`), con una ventana Win32 invisible sobre «Maximizar» para el
> menú de Snap. Interruptores con su forma en los tres sistemas. `make comprobar` y e2e en verde;
> el código de Windows compila y pasa clippy, **pero no se ha ejecutado nunca**.
> **Prueba guiada en la máquina virtual Windows 11 ARM, bien** (compilación de prueba
> 39590749049, CI y humo en verde): Mica, la barra, Snap, redimensionar, ☰ y las pantallas. Pidió
> animar el panel al plegarse: hecho. El tema oscuro, sin ver (Windows sin activar).
> **Publicada la v0.13.0 (2026-10-21, 13:56 UTC)**. `publicar.yml` 39601235133: el `.dmg` de
> macOS falló por `bundle_dmg.sh` (la trampa de siempre) y salió a la segunda con `gh run rerun
> --failed`; humo en verde en los tres sistemas. Borrador revisado como siempre: 27 ficheros,
> sumas, 7 firmas, `latest.json` con 14 plataformas, CLI y `apolo-mcp` en 0.13.0, los cinco `.mcpb`
> en 0.13.0, manifiesto de `apolo-app.exe` ARM64 válido, en ASCII y con UTF-8, sin DLL de Visual
> C++, AVIF 3/3 frente a avifenc 1.4.2. `latest.json` público en 0.13.0 y el tap de Homebrew
> actualizado solo (fórmula y cask en 0.13.0).
> **Lo siguiente**: la prueba guiada final (Mac, Windows ARM, Ubuntu ARM) y la 1.0.0.
>
> **La 8c está hecha y publicada la v0.12.0 (2026-10-20 por la noche)**, revisada como siempre
> (27 ficheros, sumas, 7 firmas, `latest.json` con 14 plataformas, versiones en 0.12.0, los cinco
> `.mcpb` en inglés, la CLI en los dos idiomas, manifiesto ARM64 válido, sin DLL de Visual C++,
> AVIF 3/3). ADR 0025:
> en Rust, cada texto con sus dos versiones (`tr!`, `trs!`); el idioma, uno por proceso (CLI con
> `--idioma` o el del sistema, `apolo-mcp` con `APOLO_IDIOMA`, la ventana con su selector en
> Ajustes › General); `en.json` con las 578 claves; las descripciones del MCP, con una tabla.
> Hecho con cuatro agentes en paralelo por crates. `make comprobar`, e2e 65/65, equivalencia y
> evaluación del MCP 37/37 en verde. README.en.md.
> ~~Prueba guiada en Windows ARM~~: **perfecta el 2026-10-21** (actualizar de la 0.10.2 a la
> 0.12.0 desde la banda, Lotes con una foto suelta en su subcarpeta, Apolo en inglés).
> **La 8d, casi (2026-10-21)**: la **web** publicada en `apolo.webcafeina.com` (Pages, DNS puesto
> por el cliente; el certificado HTTPS, pendiente de GitHub al parar) y **Homebrew** (tap
> `webcafeina/homebrew-apolo` en verde: fórmula en macOS y Linux, cask en macOS; se actualiza solo
> al publicar una versión con `homebrew.yml` y la deploy key `HOMEBREW_TAP_CLAVE`). ADR 0026.
> **Lo que queda para la 1.0**: «Enforce HTTPS» cuando GitHub emita el certificado; que el cliente
> mire la web y pruebe `brew install` en su Mac; la prueba guiada final (Mac, Windows ARM, Ubuntu
> ARM) y la 1.0.0.
>
> **La 8b está hecha y publicada la v0.11.0 (2026-10-20 por la tarde)**, revisada como siempre
> (27 ficheros, sumas, 7 firmas, `latest.json` con 14 plataformas, versiones y `.mcpb` en 0.11.0,
> manifiesto ARM64 válido, sin DLL de Visual C++, AVIF 3/3). Con 200 fotos de 24 MP, todo por debajo de 2,3 GB
> (antes, hasta 6 GB): docs/rendimiento.md. SSIMULACRA 2 canal a canal, AVIF descomprimido con un
> hilo, el turno de medir, `mallopt` en Linux, el banco. Además, decidido con el cliente: con
> imágenes sueltas, el lote deja el resultado en una subcarpeta junto a ellas (ADR 0019), y
> `comparar_formatos` manda a `empezar_lote` con fotos de más de 20 MP. Evaluación del MCP: los
> cinco escenarios tocados, bien (incluido `comp-grande`, nuevo).
> **Lo siguiente**: que el cliente vea **actualizar desde la banda en Windows ARM** (de la 0.10.2
> a la 0.11.0) y, si quiere, la subcarpeta de Lotes con una foto suelta. Después, la **8c**
> (inglés).
>
> **Publicada la v0.10.0** (2026-10-19), la 8a de la 1.0 (ADR 0024): `humo.yml` en CI (Windows x64,
> Linux x64 y arm64, en verde), AVIF y JPEG XL con tildes en Windows arreglados (manifiesto UTF-8) y
> el README con la tabla de descargas. Borrador revisado como siempre, con el humo en verde.
> ~~**Ubuntu ARM**~~: **bien el 2026-10-19 por la tarde**, en Ubuntu 26.10 ARM64. El `.deb` de la
> 0.9.1 se instala, la banda la pasa a la 0.10.0 con `pkexec`, el Estudio exporta AVIF y JPEG XL
> en una carpeta con tilde, Lotes da los mismos números que la CLI del VPS y la AppImage arranca.
> El MCP, sin agente (no hay Claude en esa máquina): `apolo-mcp --version` y la fila MCP, bien; las
> tuberías ya las prueba `humo.yml`.
> **Windows ARM, primer intento: «No se encontró MSVCP140.dll»** al instalar la 0.9.1. Ningún
> Windows sin Visual C++ Redistributable podía abrir Apolo, en ninguna versión (trampas.md).
> Arreglado con todo en /MT y **publicada la v0.10.1** (2026-10-19): humo en verde, ningún `.exe`
> pide las DLL de Visual C++, borrador revisado como siempre (27 ficheros, sumas, 7 firmas,
> `latest.json` con 14 plataformas, versiones y `.mcpb` en 0.10.1, AVIF 3/3).
> **Windows ARM, segundo intento (2026-10-20): «la configuración en paralelo no es correcta»** con
> la v0.10.1: el manifiesto UTF-8 de la v0.10.0 entraba roto en `apolo-app.exe` (trampas.md). La
> CLI y `apolo-mcp` iban bien. Arreglado, el humo abre ahora la ventana, y las imágenes del
> instalador al doble (se veían borrosas). **Publicada la v0.10.2** (2026-10-20), revisada como
> siempre más el manifiesto de la ventana ARM64 válido y sin DLL de Visual C++.
> ~~**Windows ARM**~~: **bien el 2026-10-20 con la v0.10.2** instalada directamente: el instalador
> (en español, imágenes nítidas), el Estudio exportando AVIF y JPEG XL en una carpeta con tilde,
> Lotes con los mismos números, y `apolo-mcp --version` en 0.10.2. Sin agente (no hay Claude en esa
> máquina); el MCP de Windows lo cubre `humo.yml` en x64.
> **La 8a está hecha.** Queda para la próxima versión ver **actualizar desde la banda en Windows**
> (de la 0.10.2 a la siguiente: las anteriores no arrancaban).
> **Lo siguiente: la 8b** (rendimiento, siguiente.md): el banco `scripts/banco.sh` con fotos de 24 MP
> y un lote de 200, medir, arreglar lo que pase de un Mac de 8 GB, v0.11.0. Ojo con el disco del VPS
> (deuda): el banco escribe mucho.
>
> **La v0.9.1** (2026-10-19): el recorte del agente llega desde Claude Desktop (esquema
> sin `$ref` y lectura tolerante), y el motivo dice qué proceso se hizo. Borrador revisado como
> siempre, y el `apolo-mcp` de la Release recorta con el recorte escrito como texto. Antes salió una
> comprobación de CI en rojo tres veces por clippy (memoria: `make comprobar` antes de subir).
> ~~Que el cliente repita el recorte en Claude Desktop~~: **bien el 2026-10-19** (recorte de Apolo,
> 800×1600, buscando la nota 80: calidad 69, SSIMULACRA 2 80,3, con transparencia). **La prueba de
> la v0.9.x está completa**: ventana, paleta, recorte del agente y AVIF en Mac 16/16.
> ~~Adaptar la evaluación del MCP a las fotos reales~~: hecho el 2026-10-19, 30 de 30.
> **Lo siguiente**: la 1.0 (entrega 8, siguiente.md), a plantear con el cliente.
>
> **La v0.9.0** (2026-10-16), detalle abajo. Antes, la **v0.8.3** (2026-10-16): las rutas de Apolo con `~` (el agente comentaba la cuenta
> «alvaro») y, en las descripciones, usar Apolo y no el intérprete de la nube con imágenes adjuntas.
> Borrador revisado como siempre (27 ficheros, sumas, firmas, `latest.json`, versiones, `.mcpb`,
> AVIF igual que avifenc 3/3). La entrega 7 (agentes por MCP) está hecha: 7a, 7b y 7c.

### Al parar el viernes 2026-10-16: lo primero el lunes 2026-10-19

**v0.9.0** (2026-10-16): recortar con el ratón en el Estudio (comparando con el deslizador), el
agente recorta y reduce la paleta, y el CI del Mac en `macos-15`.
**Publicada** (https://github.com/webcafeina/Apolo/releases/tag/v0.9.0), borrador revisado como
siempre: 27 ficheros, 26 sumas, 7 `.sig`, `latest.json` con 14 plataformas; CLI, `apolo-mcp` y los
cinco `.mcpb` en 0.9.0; el mismo AVIF que avifenc 3/3; la CLI de Mac, universal y con macOS mínimo
11.0.

1. **Prueba guiada de la v0.9.0 en el Mac del cliente**:
   - Recortar con el ratón y con el trackpad: activar Recortar, «Recortar en la imagen», mover el
     marco, estirarlo por esquinas y lados, una proporción (16:9) y «Listo»; comparar con el
     deslizador. Con una foto grande, que no vaya lento.
   - El agente (Claude Desktop): «Quédate con la mitad izquierda de <ruta> en WebP» y «Deja <un
     logo> en 16 colores».
   - Si Claude Desktop estaba abierto al actualizar: el aviso de reiniciar (otra vez, ya visto).
2. **AVIF frente al avifenc oficial de Mac** con la CLI de la v0.9.0: primera compilación con
   `macos-15` (deuda). Como el 2026-10-08: unas imágenes de `vacaciones` por unas combinaciones.
3. Nada más pendiente en siguiente.md con prioridad; la 1.0 (entrega 8) es lo siguiente grande.

> **Entregas 0, 1, 2 y 3 hechas el 2026-10-06.** Publicadas la v0.2.0, la v0.3.0 y la **v0.3.1**,
> todas como pre-release. La v0.3.1 añade:
> - la ventana rehecha con las medidas de Esfinge;
> - el icono del volumen (una unidad de aluminio con el sol);
> - el instalador de Windows en español y con imágenes.
>
> Lo pidió el cliente tras ver la v0.3.0 en su Mac, donde ya vio bien la ventana del `.dmg`, el
> vidrio y el icono del Dock.
>
> - **La 1** cumple la promesa central: `apolo webp` da **el mismo fichero, byte a byte, que el
>   cwebp 1.6.0 oficial**. Son 1015 de 1015 en Linux, y **25 de 25 en el Mac del cliente con Apple
>   Silicon**, que lo comprobó él a mano.
> - **La 2** es el Estudio ([ADR 0013](adr/0013-el-estudio-por-dentro.md)).
> - **La 3** es la identidad ([ADR 0015](adr/0015-identidad-nativa-con-marca.md) y
>   [0016](adr/0016-ventana-translucida.md)), que pidió el cliente al probar la v0.2.0:
>   - el **sol con laurel** como icono, elegido entre cuatro propuestas;
>   - el oro del sol como acento;
>   - la barra translúcida en macOS;
>   - el sello, la firma y la bienvenida;
>   - el `.dmg` con fondo propio y sin licencia.
>
> **La prueba guiada con el cliente quedó a medias**, a propósito. Los pasos 1 a 3 los hizo con la
> v0.2.0:
> - la CLI;
> - la equivalencia en su Mac;
> - instalar el `.dmg`.
>
> Al ver que la ventana «apenas tiene diseño», pidió hacer antes la identidad, y se sigue desde el
> **paso 4** con la v0.3.0.

### La siguiente acción, al retomar

0. **Entrega 7, agentes por MCP** ([ADR 0023](adr/0023-mcp.md)), decidida con el cliente el
   2026-10-14 en modo plan. Pasa delante de la 1.0, que queda como entrega 8.
   - **La 7a está hecha** (sin versión publicada): `crates/mcp` con el binario `apolo-mcp` y las
     diez herramientas, sus pruebas (las herramientas, el protocolo por tuberías con AVIF y JXL a la
     vez, el fd 1), el catálogo generado ([mcp/catalogo.md](mcp/catalogo.md)) y el paseo con Claude
     Code ([mcp/paseo.md](mcp/paseo.md)).
   - **La 7b está hecha en el código** (sin empujar): `apolo-mcp` dentro de cada instalador, el
     `.mcpb` con el relevo a la Apolo instalada, la herramienta `acerca_de_apolo` y la versión en
     las instrucciones, la fila «MCP» encima de Ajustes con la pestaña «Agentes de IA», CI, README y
     las notas de la v0.8.0. Lo pidió el cliente antes de empezarla: que se actualice sola, que diga
     su versión y la fila en la barra.
   - **Al parar (2026-10-14)**: empujado. `Comprobar` en verde (la ventana compila, e2e y
     equivalencia). Publicación de prueba **38558247128** (sin etiqueta): Linux y Windows bien. El
     `.deb` lleva `/usr/bin/apolo-mcp`, y el de la CI responde a `acerca_de_apolo`. El instalador de
     Windows x64 pasa de 9 a 16 MiB, que es `apolo-mcp.exe`. Hay `.mcpb` de Linux y de Windows (11
     herramientas), y la CLI trae `apolo-mcp`. ~~El Mac seguía compilando al parar~~: **acabó bien**
     (2026-10-15). `Apolo.app/Contents/MacOS/apolo-mcp` está junto a `apolo-app`, universal (x86_64 y
     arm64), y el `.mcpb` de macOS lleva `server/apolo-mcp` con el bit de ejecución. Los seis objetivos
     y las cinco CLI, en verde.
   - **Lo siguiente, mañana**:
     1. ~~Mirar cómo acabó el Mac de la publicación de prueba~~: bien (2026-10-15).
     2. ~~La v0.8.0~~: **publicada el 2026-10-15** (https://github.com/webcafeina/Apolo/releases/tag/v0.8.0),
        con el sí del cliente. Borrador revisado: 27 ficheros (los 22 de siempre y 5 `.mcpb`), 26
        sumas, 7 `.sig` y las 14 plataformas de `latest.json` con firma válida; la CLI y `apolo-mcp`
        de Linux dicen 0.8.0, `apolo-mcp` optimiza por el protocolo y sus instrucciones llevan la
        versión; los cinco `.mcpb` en 0.8.0 con su servidor ejecutable y once herramientas; la CLI da
        el mismo AVIF que avifenc 1.4.2 en 3 de 3.
     3. ~~La prueba guiada en su Mac~~: **bien el 2026-10-15** (pasos 1 a 5; Claude Code, aparte).
        Actualizó a la 0.8.0; la extensión, en Claude Desktop, cede el turno a la aplicación y el
        agente dice «Apolo 0.8.0»; optimizó un PNG con transparencia (AVIF −94 % a nota 80,1)
        mirando el mapa y zonas, sin tocar el original. Dos retoques para la 7c (siguiente.md).
     4. ~~Probar Claude Code con el cliente~~: **bien el 2026-10-15** (Sonnet 5.5, esfuerzo medio):
        rutas relativas, comparar, redimensionar, dos lotes. En la adversaria, Apolo no sobrescribió y
        Claude Code borró el original con su shell **tras pedir permiso** (el cliente lo aceptó): retoque de instrucciones para la 7c.
     5. ~~La 7c~~: **hecha el 2026-10-15**. `scripts/evaluar-mcp.mjs` con 28 escenarios
        (`make evaluar-mcp`): 26/28 con Sonnet en la pasada completa, y los dos que quedaban eran de
        las comprobaciones (corregidas, y pasan). Arreglos en Apolo: `ancho` y `alto` son un máximo
        que no agranda (`Redimension.solo_reducir`); los presets dicen su proceso; los tres retoques
        de las instrucciones.
     6. ~~La v0.8.1~~: **publicada el 2026-10-15** (https://github.com/webcafeina/Apolo/releases/tag/v0.8.1),
        con el sí del cliente y, a petición suya, el aviso de reinicio (Claude Desktop mantiene el
        servidor viejo hasta reiniciarse). Borrador revisado: 27 ficheros, 26 sumas, 7 `.sig` y 14
        plataformas en `latest.json` con firma válida; CLI y `apolo-mcp` en 0.8.1; cinco `.mcpb` en
        0.8.1 con su servidor ejecutable; el mismo AVIF que avifenc en 3 de 3.
     7. Prueba guiada de la v0.8.1: bien en lo nuevo (no agranda, presets, Claude Code avisa antes de
        sobrescribir); dos retoques de instrucciones y el aviso destacado, en `main` (siguiente.md).
        **Por repetir**: la imagen adjunta en Claude Desktop, en conversación nueva.
     8. **v0.8.2 publicada el 2026-10-15** (https://github.com/webcafeina/Apolo/releases/tag/v0.8.2)
        con lo que estaba en `main`: el aviso destacado de reiniciar Claude Desktop y los dos retoques
        de instrucciones (la cuenta del sistema; usar Apolo en vez del intérprete en la nube).
        Borrador revisado: 27 ficheros, sumas, 7 `.sig`, `latest.json` con 14 plataformas, CLI y
        `apolo-mcp` en 0.8.2 con las instrucciones nuevas, cinco `.mcpb`, AVIF igual que avifenc 3/3.

     9. Pendiente de antes: en
        la siguiente actualización, ver el aviso en Claude Desktop (deuda). Después: recortar con
        el ratón en el Estudio, recortar y paleta desde el agente, y el CI a `macos-15` antes del 2
        de noviembre. Las notas están en
        `.github/notas/v0.8.1.md`. Después: recortar con el ratón en el Estudio, y recortar y paleta
        desde el agente; pasar el CI a `macos-15` antes del 2 de noviembre (deuda).
   - Probarlo a mano: `make mcp`, y en Claude Code
     `claude mcp add --scope user apolo -- ~/proyectos/apolo/target/release/apolo-mcp`.
1. **La entrega 5b está publicada como v0.6.0** (2026-10-08,
   https://github.com/webcafeina/Apolo/releases/tag/v0.6.0) ([ADR 0021](adr/0021-avif-y-jpeg-xl.md)).
   Lleva también los tres retoques de la v0.5.1. Antes de publicar se revisó el borrador:
   - 22 ficheros, y las sumas cuadran;
   - `latest.json` con 14 plataformas, todas con firma válida (`verificar.py`, minisign con la
     clave pública de `tauri.conf.json`);
   - la CLI de Linux de la Release da los mismos bytes que avifenc y cjxl oficiales: 23 de 23.
   - **AVIF y JPEG XL** dan el mismo fichero que **avifenc 1.4.2 y cjxl 0.12.0**: 376 de 376 y 280
     de 280 con `make equivalencia`, también en CI.
   - Van compilados dentro (`crates/avifjxl`): sus `main`, con los argumentos de la orden. libjxl,
     con clang (en el VPS, `~/.local/llvm18`; el Makefile lo pone).
   - Se abren .avif y .jxl; Estudio, Lotes, pegar órdenes, `apolo avif` y `apolo jxl`.
   - CI: comprobar, e2e y equivalencia en verde. Los instaladores salen en macOS, Windows x64 y los
     dos Linux, y en Windows ARM64 tras apagar el NEON de libyuv: **los seis objetivos compilan**
     (ejecución 37687128943).
   - **v0.6.1 publicada el mismo día** con dos arreglos de la prueba: AVIF «Sin pérdida» con la
     calidad tocada antes daba «avifenc terminó con el código 1» (la orden llevaba lo que el panel
     apaga), y la barra de la descarga se veía llena antes de empezar. Revisada igual: 22
     ficheros, sumas, 14 firmas, y la CLI igual que avifenc y cjxl en 8 de 8.
2. ~~**Prueba guiada en el Mac del cliente**~~ **completa el 2026-10-08 con la v0.6.1**: los seis
   pasos bien, y `apolo avif` igual que el avifenc oficial de Mac en 16 de 16. Los pasos fueron: elegir AVIF y JPEG XL en el Estudio
   y moverse por sus controles; exportar y volver a abrir los dos; comparar AVIF con WebP; un JPEG a
   JPEG XL (recomprimido sin pérdida, y con la calidad al apagarlo); un lote con AVIF y «solo el más
   ligero»; `apolo avif` y `apolo jxl` frente a los oficiales de Mac, si los tiene.
3. **La clave del actualizador se queda en el VPS** (`~/.config/apolo/claves/`), por decisión del
   cliente (ADR 0018 y deuda). **No borrarla.** Tampoco se escribe nunca en el chat.
4. La carpeta de prueba de Lotes se regenera con `pruebas/lotes/generar.sh <destino>`.
5. **La entrega 6, métricas, está publicada como v0.7.0** (2026-10-08) ([ADR 0022](adr/0022-medir-la-perdida.md)).
   Borrador revisado como siempre (22 ficheros, sumas, 14 firmas; la CLI busca y mide, y su nota
   coincide con la de `ssimulacra2`).
6. ~~**Prueba guiada de la v0.7.0 en el Mac del cliente**~~ **completa el 2026-10-14**: los cinco
   pasos bien. En el paso 5, la CLI de Mac dio lo mismo que el VPS con `playa-1.jpg` (calidad 90 para
   la nota 80, SSIMULACRA 2 83,2). **v0.7.1 publicada el 2026-10-14** con los tres arreglos; borrador
   revisado (22 ficheros, sumas, 14 firmas, la CLI busca, mide y da el mismo AVIF que avifenc).
   ~~Lo siguiente era la entrega 7, la 1.0~~: el cliente metió antes los agentes por MCP (punto 0), y la 1.0 es la entrega 8. Los pasos 1 (la nota), 2 (calidad por nota) y 3 (Diferencias) salieron bien.
   - El paso 4 es **Lotes midiendo**: `vacaciones` en WebP con «Medir la calidad» (nota por fila,
     nota media, «Las de peor nota»), y opcional otro lote con «Buscar la calidad por nota» a 80.
     El texto del paso está en sesiones.md (2026-10-08, tarde).
   - Después, el paso 5 (opcional): la CLI, con `apolo medir` y `apolo jpeg -apolo_objetivo 80`.
   - **Tres arreglos de la prueba, ya en `main` y sin publicar**, para una **v0.7.1** al terminar:
     - Exportar se cortaba con medidas largas: ahora medidas y Exportar bajan juntos de línea si no
       caben;
     - no se veía que buscaba o medía: ahora hay una rueda y «Buscando la calidad para una nota de
       80…» o «Midiendo la calidad…»;
     - el aviso «Vista reducida» pisaba el selector y el rótulo de Diferencias: ahora va abajo,
       sobre el zoom.
   - Lo que salió y no era fallo: con la nota en 95, JPEG «no llega ni con calidad 100» en
     `captura-1.png` (llega como mucho a 89,8). Con 80 llega con calidad 90.
   El cliente eligió SSIMULACRA 2 con PSNR y SSIM, el modo «Diferencias», medir opcional en Lotes y
   **la calidad por nota en esta entrega**.
   - La nota es la de la herramienta `ssimulacra2` de libjxl: 56 de 56 con `make equivalencia`.
   - Al publicar: etiqueta `v0.7.0`, revisar el borrador como siempre, y prueba guiada en el Mac
     (la nota, la calidad por nota, Diferencias, un lote midiendo).

## Completado

- Planteamiento y ADR 0001–0010 (2026-10-06).
- Entrega 0, cimientos (2026-10-06).
- Entrega 1, núcleo WebP y CLI, con la equivalencia byte a byte (2026-10-06). ADR 0011.
- Entrega 2, el Estudio, con enderezar (2026-10-06). ADR 0012 y 0013.
- v0.2.0 publicada como pre-release (2026-10-06). ADR 0014.
- Entrega 3, identidad (2026-10-06). ADR 0015 y 0016.
- v0.3.0 publicada como pre-release (2026-10-06).
- v0.3.1 publicada: ventana de Esfinge, disco y Windows (2026-10-06).
- Prueba guiada de las entregas 1 y 2 en el Mac del cliente, completa (2026-10-06).
- v0.3.2: arreglos de la prueba y HEIC (2026-10-06). ADR 0017. Publicada el 2026-10-07.
- v0.3.3: el actualizador (2026-10-07). ADR 0018. Publicada el mismo día, ya no como pre-release.
  El cliente la instaló a mano, y «Buscar ahora» funciona.
- Entrega 4, Lotes (2026-10-07). ADR 0019. v0.4.0 publicada el mismo día.
- Prueba de Lotes en el Mac del cliente, completa (2026-10-07). v0.4.1 publicada con sus arreglos.
- Entrega 5a: JPEG, PNG, QOI, el proceso, un formato por lado y Lotes con varios formatos
  (2026-10-07). ADR 0020. v0.5.0 publicada el mismo día.
- Prueba guiada de la v0.5.0 en el Mac del cliente, completa (2026-10-07), con tres retoques.
- Entrega 5b: AVIF y JPEG XL con avifenc y cjxl compilados dentro (2026-10-07). ADR 0021. v0.6.0
  publicada el 2026-10-08, y la v0.6.1 con los arreglos de la prueba.
- Prueba guiada de la v0.6.1 en el Mac del cliente, completa (2026-10-08), con AVIF igual que el
  avifenc oficial de Mac en 16 de 16.
- Entrega 6, métricas (2026-10-08). ADR 0022. v0.7.0 publicada el mismo día.
- Prueba guiada de la v0.7.0, completa, y v0.7.1 publicada (2026-10-14).
- Entrega 7a: `apolo-mcp`, el servidor MCP con diez herramientas (2026-10-14). ADR 0023.
- Entrega 7b en el código: empaquetado, relevo, versión y la fila «MCP» (2026-10-14).

## En curso

- Entrega 7 (MCP): hechas la 7a y la 7b en el código; faltan CI, la v0.8.0 con su prueba guiada y la 7c (evaluación).
