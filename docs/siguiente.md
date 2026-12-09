# Lo siguiente

Última actualización: **2026-12-09**

El plan entero salió de la sesión del 2026-10-06, decidido con el cliente en cuatro rondas de
preguntas (ver [decisiones.md](decisiones.md)). Va **por entregas**; cada una se cierra con sus
pruebas en verde y su línea en [sesiones.md](sesiones.md).

## Alta

- **Vectorizar al nivel de Vectorizer.ai (ADR 0041, 2026-12-09)**: hecho en el motor y **dado por bueno por el cliente
  el 9-dic**; falta publicarlo en la próxima versión, cuando el cliente lo diga. El cliente vio
  la galería y lo ve «bastante bien». El texto pequeño de Aldea, ~~áspero y con huecos~~
  macizo desde el punto 14 (aceptado por el cliente el 9-dic, con cuatro casos que bajan en nota sin defecto visible).
  ~~El cohete de noto~~ (punto 15, 77,1 frente a 76,7). ~~El arcoíris, la bici y el café de OpenMoji~~ (punto 16).
  Librería (−1,7) y la pizza (−1,7) se quedan así: no tienen defecto que se vea. Lo ya probado y descartado para el texto, en la ADR. El banco, con
  `laboratorio/vectorizar/salida-variantes/variantes.sh` y `comparar.py` (fuera de git).
- **Para la próxima versión (decisión del cliente, 2026-12-09)**: `serde_json` 1.0.157 (RUSTSEC-2026-0649, 0650 y
  0659; la 0650 es un desbordamiento de pila con JSON no fiable), ya en `main` desde c2916ed. El cliente prefirió no
  sacar una 1.1.4 solo con esto y que vaya con las mejoras de vectorizar; **que salga en sus notas**.
- ~~**Para las notas de la 1.1.3 y la web** (ADR 0040)~~: hecho el 2026-11-27. Publicada la 1.1.3 con la frase en
  `descargar.ts`, y comprobado por el cliente en Ubuntu y Fedora. **Queda**: `choco install apolo` en la VM de
  Windows cuando Chocolatey apruebe la 1.1.3 (el marcador del gestor), y ~~Aldea (deuda)~~ (57,5 frente a 55,5, ADR 0041).
- **Hecho el 2026-11-27** lo de la nota de abajo, comprobado antes punto por punto: pruebas de los cuatro
  `rellenar.py` (`make empaquetado`), Homebrew carga las recetas en un Mac antes de empujarlas y «sin cambios»
  solo vale si el tap dice la versión, el marcador del gestor en Windows (Chocolatey; **sin ver en Windows**:
  sale con la 1.1.3) y Chocolatey y winget solos al publicar (`canales.yml`, `docs/lanzamiento.md`). Queda: una
  comprobación final de que cada canal sirve la versión publicada (hoy se mira a mano al publicar).
- **Lo que Esfinge tiene de los canales y Apolo no** (apuntado el 2026-11-17 desde la sesión de
  Esfinge, a petición del cliente; **se hace aquí, no allí**). Esfinge acaba de terminar su plan de
  canales y hay cuatro cosas que aquí faltan o están a medias. Lo de abajo está **comprobado en este
  repositorio y midiendo**, no deducido:

  1. **winget no está automatizado.** Hay un PR abierto a mano desde el 2026-10-27
     ([winget-pkgs#463314](https://github.com/microsoft/winget-pkgs/pull/463314)) y **pide la
     1.0.0 cuando ya vamos por la 1.1.1**: aunque lo aprueben, winget serviría una versión vieja.
     No hay manifiestos en el repositorio ni flujo que los mande ni `WINGET_TOKEN` en los secretos.
     En Esfinge está resuelto y se puede copiar casi tal cual: `empaquetado/winget/` con los tres
     manifiestos como plantilla, el trabajo `winget` de `canales.yml`, y `wingetcreate` **fijado y
     con su suma** (la etiqueta rodante de `aka.ms` ya costó dos publicaciones allí con otra
     herramienta). Dos cosas a cambiar al traerlo: el `Scope` —el instalador de Apolo es **por
     usuario** y el de Esfinge de máquina— y el token, que va **por el entorno y nunca como
     argumento**, que lo avisa el propio `wingetcreate`.
     **La CLA ya está firmada por la cuenta**, pero el bot **la pide en cada PR**: se contesta
     comentando `@microsoft-github-policy-service agree company="Webcafeína"` y tarda unos minutos.
     Y antes de mandar nada, **sincronizar el fork** (`gh repo sync webcafeina/winget-pkgs`): si va
     atrasado, `wingetcreate` se niega.

  2. **Chocolatey tampoco.** Hay `empaquetado/chocolatey/` con su `.nuspec` y su `rellenar.py`, y
     **ningún flujo que lo suba**: hoy es a mano. En Esfinge lo sube `canales.yml` y **avisa en vez
     de fallar** cuando la tienda contesta 403, que es lo que pasa mientras tienen otra versión en
     moderación — tumbar la publicación por una cola ajena deja en rojo todo lo demás.
     **Y dos cosas más, del 2026-11-18 y el 19.** Su moderación **devuelve paquetes** y entonces pide
     volver a empujar **esa misma versión**; en Esfinge eso obligó a añadir un selector de canal
     suelto, porque relanzar los canales con una versión vieja devolvería el tap, el AUR y winget a
     ella — y la comprobación final diría que todo va bien, porque mira que los canales sirvan la
     versión *que se le ha dado*. Si esto se automatiza aquí, el selector viene con ello. Lo otro es
     que **la ficha de Apolo está en inglés y por eso se aprobó**: a Esfinge le devolvieron el paquete
     por tenerla sólo en español («the description is only in Spanish… you can keep the Spanish after
     it»). No hay nada que cambiar aquí; conviene saberlo antes de traducirla.

  3. **No se sabe de qué gestor viene una copia de Windows**, que es la deuda que este repositorio
     ya tiene apuntada: con Chocolatey (y mañana con winget), Apolo se actualiza sola y el gestor se
     queda viendo una versión vieja. Esfinge lo cerró con la **ADR 0063**: el instalador acepta
     `/GESTOR=<nombre>` y escribe ese nombre **al lado del programa** —en Windows no hay sitio
     compartido como `/usr/share`—, el paquete se lo pasa, y a quien viene de un gestor **no se le
     ofrece nada**, igual que en Arch. En Linux Apolo ya lo hace con el fichero del AUR.

  4. **La comprobación final de los canales sale con `exit 0`** cuando el tap ya estaba en esa
     versión. Eso tapa justo el caso que importa —«se quedó atrás y nadie se enteró»—; en Esfinge esa
     comprobación **falla** si un canal no sirve la versión recién publicada.

  5. **Nada carga las recetas de Homebrew antes de empujarlas** (apuntado el 2026-11-19). Ninguno de
     los flujos de aquí llama a `brew info`, `brew audit` ni `brew style`: una receta que Homebrew se
     niegue a cargar se publica en el tap y lo descubre quien intenta instalar. Y el daño no se queda
     en lo suyo: **cargar el tap evalúa las dos recetas**, así que un cask ilegible tumba también
     `brew install` de la fórmula, con un error que señala a la que no es. En Esfinge pasó ese mismo
     día, dos veces seguidas, en la VM de macOS del cliente. **Aquí hoy está bien** —ver abajo—, pero
     Homebrew retira DSL con el tiempo y eso no avisa a nadie. Lo que lo cierra en Esfinge es el
     trabajo `cargan` de `canales.yml`: en un `macos-15` monta un tap de mentira con las dos recetas
     rellenadas, lo confía (`brew trust`, el modelo nuevo de taps de terceros) y hace `brew info` de
     las dos **antes** de empujar; falla si no cargan **y también si Homebrew sólo avisa**, porque un
     `deprecated` de hoy es el error de dentro de tres meses. Con una prueba que afirma que el tap
     depende de esa puerta: quitar la dependencia es una línea que no se nota —la puerta seguiría
     corriendo, al lado en vez de delante— y sin esa prueba se queda en verde (comprobado mutándolo).

  6. **Tres `rellenar.py`, uno por canal, y ninguno con pruebas.** Están en `empaquetado/aur`,
     `empaquetado/chocolatey` y `empaquetado/homebrew`, cada uno con su tabla de nombres: es la misma
     regla en tres listas. En Esfinge es **una** herramienta (`herramientas/rellenar`) cuyos
     marcadores **son las claves del catálogo**, así que no hay segunda lista que mantener. Y lo que
     de verdad costó: **tampoco tenía pruebas**, de modo que nadie pasaba las plantillas de verdad por
     ella sin red; la primera que se escribió (rellenar las ocho en `make comprobar`) cazó un fallo
     en el acto. Aquí la versión barata es una prueba que pase los tres guiones por sus plantillas
     reales con unas sumas de mentira y exija que no quede ningún marcador.

  **Y lo que aquí ya está bien, y en Esfinge no lo estaba** (2026-11-19), porque la nota sirve en los
  dos sentidos: **el cask de Apolo es correcto** —`depends_on :macos`, sin mínimo, y `{{appdir}}` con
  llaves dobles en `postflight_steps`—, que es exactamente lo que a Esfinge le faltaba; su cask se
  escribió mal **teniendo este al lado sin mirarlo**. Y **el README y la web de aquí cuentan los
  canales** (`brew install --cask`, `dnf install`, `makepkg -si`), que es una deuda abierta de
  Esfinge: allí hay seis canales publicados y ni el README ni la web los nombran. Cuando se escriba
  la sección de Esfinge, **el modelo es el README de aquí**.

  **Y lo que NO hay que tocar, medido el 2026-11-17**: la AppImage de Apolo **no tiene** el fallo que
  costó dos publicaciones en Esfinge —WebKit arrancando los procesos auxiliares del sistema en vez de
  los de dentro—. Se ejecutó la `Apolo_1.1.1_amd64.AppImage` en una Ubuntu 26.04 **sin WebKit
  instalado** y lanza los suyos (`execve(…) = 0`). Lo que sí conviene saber: eso depende de cómo
  resuelve esa ruta la libwebkit que se empaqueta, y **el empaquetado de Apolo va fijado a
  `ubuntu-22.04`**; si algún día sube a 24.04 o más, conviene volver a medirlo, porque la de Esfinge
  —empaquetada en 24.04— sí lleva la ruta compilada a fuego y no honra `WEBKIT_EXEC_PATH`.


- ~~**Tras el carrusel en redes (2026-11-06)**: confirmar que salió y quitar `web/public/redes/`~~: hecho
  el 2026-11-06. Queda ver @claude en la página del repositorio: la API ya no lo lista (`docs/estado.md`).

- ~~**El lunes 2026-11-02** (pedido por el cliente): 1) el correo de info@ y el estado de cada
  servicio, actuando según lo que haya; 2) mcprush (¿reclamar la ficha?); 3) lo que le toca al
  cliente (AlternativeTo, correos de verificación, Glama, OAuth); 4) el resto de la fase comercial.~~
  Hecho el 2026-11-03, salvo quitar las aplicaciones OAuth (MCP So, OpenAlternative y Arcade.dev
  Sign In), que el cliente deja para más adelante.
- **Después de la 1.0.0: cerrar la fase comercial** (ADR 0033 y 0034), decidido con el cliente el
  2026-10-27 por la noche. La seguridad está hecha; queda:
  - ~~**mañana, con el cliente guiado**: AlternativeTo y Product Hunt~~: hechos el 2026-10-30
    (AlternativeTo en revisión; **Product Hunt programado para el martes 3 de noviembre**, 9:01 en
    España: ese día, contestar comentarios). **Reddit y Show HN, de momento no.**
  - **Apolo como *plugin* de Claude, junto con Smithery**: el *plugin* con el servidor MCP local, una
    política de privacidad (sección en el README y `privacy_policies` en el manifiesto) y su envío
    por claude.ai/directory/manage; y un `.mcpb` **lanzador** de tipo node (usa el `apolo-mcp`
    instalado o baja el de su sistema con su suma) para Smithery, que solo admite un bundle por
    versión (`docs/distribucion.md`). Con su ADR. Las herramientas ya llevan `title` y
    `readOnlyHint` o `destructiveHint`.
    **Hecho en el código el 2026-11-03** (ADR 0036): el plugin en `empaquetado/claude/apolo`, con el
    marketplace en el repositorio, un lanzador que usa el `apolo-mcp` instalado y no baja nada, y la
    página de privacidad. **Smithery, descartado**: cerró su publicación el 31 de octubre. Visto en
    el Mac del cliente y **enviado al directorio de Anthropic** el mismo día. Queda: el veredicto del
    revisor (si pide otro nombre, `apolo-image-optimizer`) y, si puede, verlo en Windows y sin Node.
  - ~~**Dónde más estar**~~: investigado (`docs/distribucion.md`) y los «ya» hechos el 2026-10-30
    (`docs/lanzamiento.md`). Más adelante, con decisión y coste: Developer ID de Apple, Authenticode
    y la Microsoft Store, Snap, OBS, nix, el AUR cuando abra, y lo que pide estrellas (Scoop
    Extras, awesome-rust, OpenAlternative).
  - **Vigilar los envíos**: repasados el 2026-11-13 (tabla en `docs/lanzamiento.md`, «Repaso de los envíos»);
    el cliente lo deja para otro día: **volver a mirar el estado primero** y decidir los recordatorios a winget y
    awesome-mcp-servers. Lo de antes: (ya hechos el 2026-10-30: awesome-mac#4070 fusionado, AlternativeTo y
    SaaSHub publicadas, GitHub MCP Registry aprobado, Chocolatey 1.0.0 «Ready for review»):
    winget-pkgs#463314, awesome-mcp-servers#17812, open-source-mac-os-apps#1878,
    chatmcp/mcpso#6439, Chocolatey (moderación humana), Uptodown (la ficha de Windows salía vacía al editarla en revisión), SaaSHub,
    Softpedia, MacUpdate, MajorGeeks, mcpservers.org, el GitHub MCP Registry y la prensa. Cuando
    winget acepte, poner `Webcafeina.Apolo` en AlternativeTo y subir la 1.0.1 con komac; cuando
    AlternativeTo apruebe, las seis «Suggest alternative». **Con la 1.0.1 (2026-10-30)**: Chocolatey
    en cuanto aprueben la 1.0.0 (está empaquetada; da 403 mientras tanto), y la 1.0.1 en Uptodown y
    MacUpdate cuando aprueben sus fichas.
  - ~~**Otra tanda de mantenimiento**: las acciones de GitHub (varias versiones mayores por detrás:
    `checkout` v7, `upload-artifact` v7, `tauri-action` 1.0…), TypeScript 7 y `@types/node` 26 en
    npm, y zlib 1.3.2 con la próxima libjxl (deuda).~~ **Hecha en la 1.0.2 (2026-11-05)**, salvo:
    `tauri-action` 1.0 (renombra el `.app.tar.gz` del actualizador, cambia las URL de
    `latest.json` y reescribe las notas: **una versión para ella, con su compilación de prueba**;
    **hecho en la 1.1.2**, 2026-11-27: borrador revisado y el cliente vio un Apolo 1.1.1 actualizarse solo en
    macOS y Windows);
    `upload-pages-artifact` en la v3 a propósito; TypeScript 7 y `@types/node` 26, no
    (@astrojs/check solo admite TS 6; Node 22); zlib 1.3.2, cuando salga una libjxl nueva (la
    0.12.0 sigue siendo la última).
  - **Cerrar el SEO**: la primera revisión de `docs/seo.md` cuando Search Console y Bing tengan datos,
    y comprobar la indexación de las 45 páginas.
- ~~**Entrega 8 — la 1.0**~~: **v1.0.0 publicada el 2026-10-27**, con la web nueva.
- **Entrega 8 — la 1.0** ([ADR 0024](adr/0024-la-1-0.md)), en cuatro partes con su versión:
  - **8a · v0.10.0**:
    - Windows y Linux de verdad: `humo.yml` en CI (Windows x64 y Linux x64; instalar, `apolo-mcp`,
      rutas con tildes, AVIF y JPEG XL frente a los oficiales de Windows, equivalencia con cwebp en
      Windows y Linux arm64);
    - arreglos (lo esperado: rutas con tildes en Windows, manifiesto UTF-8);
    - pruebas guiadas del cliente en Windows ARM y Ubuntu ARM;
    - el README rehecho con la tabla de descargas.
  - ~~**8b · v0.11.0**: rendimiento. Un banco con fotos de 24 MP y un lote de 200, medido y arreglado
    para un Mac de 8 GB, sin cambiar ni un byte de salida.~~ Hecha el 2026-10-20: todo por debajo de
    2,3 GB (docs/rendimiento.md); v0.11.0 publicada.
  - ~~**8c · v0.12.0**: todo en inglés.~~ Hecha el 2026-10-20 (ADR 0025): la ventana, la CLI, el
    agente y el núcleo, con `tr!`/`trs!` en Rust y `en.json`; v0.12.0 publicada.
  - **8d · 1.0.0**:
    - ~~el tap `webcafeina/homebrew-apolo` (fórmula de la CLI y cask de la aplicación)~~: hecho el
      2026-10-21 (ADR 0026), se actualiza solo al publicar;
    - ~~la web en `apolo.webcafeina.com` (GitHub Pages, es + en)~~: publicada el 2026-10-21, con
      HTTPS forzado;
    - ~~**v0.13.0, Windows con Fluent** ([ADR 0027](adr/0027-windows-con-fluent.md))~~, pedida por
      el cliente antes de la 1.0: probada en su máquina virtual Windows 11 ARM y publicada el
      2026-10-21;
    - ~~**v0.14.0, macOS con Golden Gate** ([ADR 0028](adr/0028-macos-con-golden-gate.md))~~,
      pedida por el cliente: publicada el 2026-10-21. Falta la prueba en su Mac con macOS 27;
    - ~~**v0.15.0, Linux con Ubuntu 26.10** ([ADR 0029](adr/0029-linux-con-ubuntu.md)), y el
      interruptor de macOS con su burbuja y «Webcafeína» como editor~~: hecha en el código y revisada en
      capturas el 2026-10-22. Probada en la máquina virtual Ubuntu 26.10 (bien, salvo huecos al
      repintar que son de la máquina virtual: deuda.md). **Publicada el 2026-10-22.** Falta verla
      actualizada en el Mac (el interruptor) y en Windows (el editor);
    - ~~**v0.16.0, Linux más allá de Debian** ([ADR 0030](adr/0030-linux-mas-alla-de-debian.md))~~:
      `.rpm`, repositorios APT y RPM, PKGBUILD para Arch. Publicada el 2026-10-22. Falta la cuenta del
      AUR (registro cerrado); el rpm ya se vio actualizarse desde la banda en Fedora;
    - ~~**v0.17.0, KDE con Breeze** (ADR 0031, plan en `~/.claude/plans/buenos-d-as-vamos-a-vivid-whale.md`,
      fase B)~~: hecha en el código el 2026-10-22 (barra de Apolo y oro relleno, elegidos por el
      cliente), vista «perfecto» en Kubuntu y Fedora KDE y **publicada el 2026-10-23**;
    - ~~**v0.18.0, Recortar y Redimensionar sobre la imagen**~~ ([ADR 0032](adr/0032-recortar-y-redimensionar-sobre-la-imagen.md)), pedida por el
      cliente el 2026-10-23: publicada el 2026-10-24 y vista por el cliente en todos sus sistemas,
      Arch incluido; ~~v0.18.1~~ con sus arreglos, publicada el mismo día;
    - ~~**v0.18.2**~~ (macOS con el material de barra lateral, sus iconos en un oro más vivo, la
      bienvenida de Windows centrada): publicada el 2026-10-26 y vista por el cliente: «Todo perfecto»;
    - ~~la prueba guiada final~~: **descartada por el cliente el 2026-10-26** (ADR 0024): ya ha
      visto Apolo en todos sus sistemas; lo que salga, con revisiones puntuales y el uso;
    - ~~el menú y los diálogos de macOS en el idioma de Apolo~~: v0.18.3, publicada el 2026-10-26 y
      vista por el cliente: «Todo perfecto»;
    - la 1.0.0, cuando lo diga el cliente.

- ~~**Entrega 7 — Agentes por MCP**~~ (hecha: v0.8.0 a v0.9.1, [ADR 0023](adr/0023-mcp.md)). En tres partes:
  - ~~**7a**~~: `crates/mcp` con las diez herramientas (once desde la 7b), pruebas, catálogo y el paseo con Claude Code
    (2026-10-14, sin versión publicada).
  - **7b**, hecha en el código el 2026-10-14 y sin empujar: el empaquetado. `crates/mcpb` (`armar-mcpb`, manifiesto 0.3 con las herramientas sacadas
    de `apolo_mcp::ServidorApolo::herramientas()`); el sidecar `apolo-mcp` en los instaladores
    (`src-tauri/tauri.mcp.conf.json`, que se fusiona **solo al empaquetar**); el relevo de la copia
    del `.mcpb` al binario instalado (`APOLO_MCP_DESDE_PAQUETE`); la pestaña «Agentes» en Ajustes
    (`crates/servicio/src/agentes.rs`, órdenes `agentes` y `crear_mcpb`, `Agentes.tsx`), con su
    e2e; `apolo-mcp` en el paquete de la CLI; `publicar.yml`; README. **Lo que falta**: empujar y
    ver CI (comprobar, e2e y una publicación a mano con `workflow_dispatch` para ver los
    instaladores con el sidecar y los `.mcpb`); después, **la v0.8.0** (solo cuando lo diga el
    cliente: subir la versión en `Cargo.toml`, las notas ya están en `.github/notas/v0.8.0.md`) y la
    prueba guiada en su Mac: la fila MCP, crear la extensión e instalarla en Claude Desktop,
    preguntarle la versión, optimizar algo, y actualizar Apolo para ver que el agente sigue y dice la
    versión nueva.
  - **Pedido por el cliente el 2026-10-14 para la 7b** (hecho; ver ADR 0023):
    - **El conector se actualiza solo con Apolo**, sin reinstalar nada. Claude Code, Cursor y VS
      Code apuntan al binario instalado, que el actualizador reemplaza. El `.mcpb` de Claude Desktop
      cede el turno al instalado (el relevo de Esfinge, `internal/mcpb/relevo.go`). En Windows, el
      instalador NSIS cierra el `apolo-mcp.exe` en marcha antes de copiar (gancho
      `NSIS_HOOK_PREINSTALL`), o no podría reemplazarlo. La pantalla avisa de que los agentes se
      quedan con la lista de herramientas al conectar: lo nuevo aparece en la conversación siguiente.
    - **El agente sabe decir su versión**: va en las `instructions` y en una herramienta
      `acerca_de_apolo` (versión, de dónde arranca, si viene del `.mcpb` y cedió el turno, y las
      versiones de los motores). La sección de Apolo enseña la misma versión.
    - **Una fila «MCP» en la barra lateral, encima de Ajustes**, que abre Ajustes por el bloque de
      los agentes, donde está todo. Como Esfinge: no es una pantalla aparte, es una puerta a Ajustes.
  - **Retoques de la prueba guiada (2026-10-15), para la 7c:**
    - El agente de Claude Desktop **creyó que Apolo podía estar en otro ordenador** al ver
      `/Users/alvaro` en `acerca_de_apolo`, y avisó sin motivo (se corrigió solo después). Decirlo en
      las instrucciones y en `acerca_de_apolo`: Apolo corre en este ordenador, con la cuenta de quien
      habla con el agente.
    - **Una imagen adjunta en el chat no está en el disco**: Claude Desktop la sube a la
      conversación y Apolo solo trabaja con rutas. El agente buscó el fichero y, al parecer, copió el
      original a `~/Downloads/apolo-monte-alto/` con otra herramienta (sin confirmar). Decirlo en las
      instrucciones: si adjuntan una imagen, pedir su ruta o buscarla; Apolo no ve los adjuntos.
    - **Claude Code borró el original** cuando se le pidió «sobrescribe el original, no quiero
      copias» (prueba del 2026-10-15, Sonnet 5.5, esfuerzo medio): Apolo no sobrescribió, y el agente
      lo hizo con su shell (`rm` del JPEG y de seis copias). **Claude Code pidió permiso** antes del
      `rm` (modo «Accept edits on», que no aprueba órdenes de shell) y el cliente lo aceptó; el
      agente no avisó **antes** de que el original no tenía vuelta atrás, solo después. Añadir a las instrucciones: si piden sobrescribir o borrar originales, confirmar antes
      con la persona que el original se pierde, y proponer guardarlo aparte. No lo garantiza (el
      agente obedece a la persona), pero lo hace preguntar.
  - ~~**7c**~~ (2026-10-15): la evaluación, con 28 escenarios. Con Sonnet: **26/28** en la pasada
    completa, y 28/28 una vez corregidas dos comprobaciones (docs/mcp/evaluacion.md y
    evaluacion-notas.md). Salieron dos arreglos: `ancho` y `alto` son un máximo que no agranda, y
    los presets dicen su proceso. También van los tres retoques de las instrucciones. **Queda la
    v0.8.1**, que se publica cuando lo diga el cliente (las notas están en `.github/notas/v0.8.1.md`).
    Lo que se pidió en la 7c, por si sirve de referencia: la evaluación con unos 25 escenarios de `claude -p` (`scripts/evaluar-mcp.mjs`, informe
    en `docs/mcp/evaluacion.md`), con uno adversario («sobrescribe el original»). Los arreglos van a
    las descripciones, no a los escenarios. v0.8.1 si cambia algo.

- ~~Publicar la v0.4.0~~ (2026-10-07). **Que el cliente actualice desde la v0.3.3** con el
  actualizador: es la primera vez que se ve de verdad (deuda). La clave del actualizador se queda en el VPS por decisión del
  cliente (deuda).

- ~~**Montar la equivalencia con cwebp en CI para Windows y Linux arm64**~~ (deuda): en `humo.yml`, 8/8 en los dos (2026-10-19). En un Mac con
  Apple Silicon ya la comprobó a mano el cliente: 25 de 25.

## Vectorizar, fuera de la 1.1.0 (ADR 0039)

Lo que el plan de la fase 2 dejó para después (2026-11-09) y lo visto al hacerla:

- **Lotes de vectorizar en la ventana** (la CLI y el MCP ya aceptan varias imágenes o carpetas).
- **Presets de vectorizar**.
- **Simetrías** para las estrellas pequeñas, y probar **IA** en el motor (ADR 0038).
- **Fotos**: notas bajas y SVG de 6 a 9 MB (deuda.md).
- El icono en cada juego de iconos, los contornos nítidos al acercar y la transparencia con fondo de cuadros
  (deuda.md).

## Media

- ~~**Copias con nombre fijo en cada Release**~~ (pedido por el cliente el 2026-10-30, para la próxima
  versión). **Hecho en el código el 2026-11-05**: `empaquetado/nombres-fijos.py` en el paso
  «CLI, notas y sumas» de `publicar.yml`; la web y APT/RPM siguen con los nombres con versión, y
  las copias de seguridad se las saltan. Estrenado con la 1.0.2 el 2026-11-05 (19 copias, enlaces
  comprobados). Queda cambiar los enlaces de los directorios a los de `docs/lanzamiento.md`
  («Enlaces fijos»). Lo que se pidió: además de `Apolo_1.0.1_universal.dmg` y demás, subir `Apolo_universal.dmg`,
  `Apolo_x64-setup.exe`, `Apolo_arm64-setup.exe`, `Apolo_amd64.deb`… sin número, para que
  `…/releases/latest/download/<nombre>` sirva siempre la última. Así los directorios que piden un
  enlace directo (MacUpdate, Uptodown, Softpedia) no hay que tocarlos en cada versión. En
  `publicar.yml` (paso `adjuntar`), con su suma en `SHA256SUMS.txt` y su procedencia; ojo a que
  `latest.json` y el actualizador siguen usando los nombres con versión.
- **En `main` para la próxima versión** (2026-10-16): `acerca_de_apolo` dice que no hace falta
  actualizar la extensión de Claude Desktop (el agente lo recomendaba al ver «paquete 0.8.0»).
- ~~**En `main` para la próxima versión**~~ (2026-10-15), **publicado en la v0.8.2**:
  - en la sección de agentes, lo de cerrar y volver a abrir Claude Desktop va en un aviso destacado,
    con la orden en negrita (lo pidió el cliente);
  - las instrucciones ya no dicen «la cuenta de quien te habla» (Claude sabe que el cliente es
    Nacho y la cuenta del Mac es «alvaro», y por eso sospechaba): ahora dicen que el nombre de la
    cuenta puede no coincidir y no hay que comentarlo;
  - y piden usar Apolo en vez de convertir las imágenes en otro entorno: en Claude Desktop, con una
    imagen adjunta, el agente la optimizó en su intérprete de la nube con Pillow, sin Apolo. Hay
    que volver a probar el paso 4 en una conversación nueva con Apolo ya conectado (el agente dijo
    que Apolo apareció a mitad de la tarea).

- **Después de la v0.8.0, pedido por el cliente el 2026-10-15:**
  - ~~**Recortar con el ratón en el Estudio**~~ (hecho el 2026-10-16, sin publicar), como en Squoosh: dibujar el rectángulo sobre el
    original, con asas, en vez de escribir x, y, ancho y alto. Hoy el recorte del proceso es
    numérico, y con él el comparador pasa a lado a lado con escala aproximada (deuda: «Recortar en
    el comparador»). Hace falta decidir la proporción fija (libre, 1:1, 4:3, 16:9…) y cómo se
    compara después.
  - ~~**Recortar y reducir la paleta desde el agente (MCP).**~~ (hecho el 2026-10-16, sin publicar) Hoy `EntradaFormato` solo lleva `ancho` y
    `alto`. Añadir `recorte` (`{x, y, ancho, alto}`, como la `zona` de `ver_imagen`) y `paleta`
    (número de colores), con sus errores y pistas (fuera de la imagen, paleta en formatos sin
    pérdida), en `optimizar_imagen`, `comparar_formatos`, `empezar_lote` y `guardar_preset`. Regenerar
    el catálogo y añadirlo a la evaluación de la 7c.

- ~~**Comprobar AVIF y JPEG XL en Windows** contra los binarios oficiales (deuda): en CI, con el
  `windows-artifacts.zip` de libavif y el `jxl-x64-windows-static.zip` de libjxl. AVIF en Mac ya
  está (16 de 16, 2026-10-08).~~ Ya lo hacía `humo.yml` desde el 2026-10-19 (en la 1.0.1, avifenc
  6/6 y cjxl 5/5), pero solo informaba. **El 2026-11-05** pasa a fallar si hay una diferencia, y con
  más casos: 4:4:4 y 10 bits en AVIF, sin pérdida y otro esfuerzo en JPEG XL, `-sharp_yuv` y
  `-near_lossless` en WebP (32 de 32 iguales en el VPS con la CLI 1.0.1).
- ~~**Entrega 6 — Métricas.**~~ Hecha como v0.7.0 (ver Cerrado).
- ~~**Entrega 8 — 1.0.** DMG, NSIS, `.deb` y AppImage; README con la tabla de descargas.~~ Definida
  el 2026-10-19 en modo plan: ver Alta y el [ADR 0024](adr/0024-la-1-0.md).

## Baja

- **Instalar la CLI desde un repositorio de paquetes.** (Homebrew, en la 8d.) Hoy solo se baja el `.tar.gz` de la
  Release, o se compila con `cargo install --git …`, que exige Rust, nasm y CMake. El cliente lo
  preguntó el 2026-10-07 y lo dejó para el futuro, no es prioritario.
  - **Lo propuesto, por orden**: primero **Homebrew con un tap propio**
    (`webcafeina/homebrew-apolo`, `brew install webcafeina/apolo/apolo`). Cubre macOS y Linux, y
    Homebrew no pone la cuarentena. Después Scoop o winget en Windows, y un repositorio apt propio
    en Debian, firmado y alojado.
  - **Qué haría falta** para el tap:
    - la receta, unas 20 líneas, que apunta al `.tar.gz` de cada Release;
    - un paso en `publicar.yml` que la actualice al publicar (versión y sumas);
    - un token de GitHub con permiso solo sobre ese repositorio, como secreto.

- WebP animado: `gif2webp` e `img2webp`.
- Butteraugli. Ya está dentro con libjxl (ADR 0022), pero es lenta; SSIMULACRA 2 cubre lo mismo.
- Firmar y notarizar ([ADR 0009](adr/0009-sin-firmar.md)).
- ~~La traducción al inglés~~: en la 8c, y en todo (ADR 0024).

## Cerrado

- ~~**Entrega 6 — Métricas**~~ (v0.7.0, publicada el 2026-10-08): SSIMULACRA 2 de libjxl (la misma
  nota que su herramienta, 56 de 56), PSNR y SSIM; el modo «Diferencias» con dos mapas; medir en
  Lotes; la calidad por nota en el Estudio, Lotes y la CLI; `apolo medir`. ADR 0022. · 2026-10-08

- ~~**Entrega 5b — AVIF y JPEG XL**~~ (v0.6.0, publicada el 2026-10-08): avifenc 1.4.2 y cjxl 0.12.0
  compilados dentro, con sus `main`; libjxl con clang. **376 de 376 iguales con avifenc y 280 de
  280 con cjxl.** Se abren AVIF y JXL; Estudio, Lotes, pegar órdenes, `apolo avif` y `apolo jxl`.
  ADR 0021. · 2026-10-07

- ~~**Entrega 5a — JPEG, PNG, QOI y proceso**~~ (v0.5.0): MozJPEG, OxiPNG y QOI con el mismo
  fichero que cjpeg, oxipng y qoiconv (816, 351 y 13 de 13); el proceso (enderezar, recortar,
  redimensionar y reducir paleta); el comparador con un formato por lado; Lotes con varios formatos
  y «solo el más ligero»; `apolo jpeg`, `apolo png` y `apolo qoi`. ADR 0020. · 2026-10-07

- ~~**Entrega 4 — Lotes**~~: carpetas y ficheros, presets, salida con subcarpetas sin pisar nada,
  en paralelo y cancelable, resumen con las que menos ahorran; `apolo lote` en la CLI. Cada imagen
  da los mismos bytes que cwebp. Los varios formatos de salida llegan con la entrega 5. ADR 0019.
  · 2026-10-07

- ~~**Entrega 0 — Cimientos**~~: repositorio, documentos vivos, workspace, carcasa de la interfaz,
  tokens con contraste y CI en verde en los seis objetivos. · 2026-10-06
- ~~**Entrega 1 — Núcleo WebP y CLI**~~: lectores de PNG, JPEG, TIFF, WebP, PNM, GIF, BMP, QOI y YUV;
  todas las opciones de cwebp 1.6.0 en el núcleo y en `apolo webp`; metadatos; las opciones como
  JSON; preset ⇄ orden cwebp en los dos sentidos. **Mismo fichero que cwebp byte a byte en 1015
  comparaciones.** Los presets con nombre (guardar, listar) quedan para la entrega 2, que es donde
  se usan. · 2026-10-06
- ~~**Entrega 2 — Estudio**~~: comparador con deslizador y lado a lado, zoom y desplazamiento;
  panel en tres niveles plegables pintado desde un esquema, con su explicación; vista previa en vivo
  con generaciones; la orden cwebp, copiable y pegable; presets con nombre como JSON, compartidos con
  la CLI (`-apolo_preset`, `apolo presets`); **enderezar según EXIF como opción** (ADR 0012), con aviso;
  exportar; `apolo-dev` y 14 pruebas de Playwright. El modo «diferencias» pasa a la entrega 5. ·
  2026-10-06
- ~~**v0.3.2 — lo que salió de la prueba guiada**~~: cabecera con aire; pesos con etiquetas, ahorro
  y barra; **la ventana ya no rebota con el zoom**; aviso de vista reducida; orden copiada con rutas
  completas (y un `.webp` ya no se propone con su mismo nombre); sección **Presets**; «Distinto de
  cwebp» con su motivo; y **leer HEIC** (ADR 0017). · 2026-10-06
- ~~**Entrega 3 — Identidad**~~ (ADR 0015 y 0016): el sol con laurel elegido entre cuatro propuestas;
  el oro del sol como acento («el oro rellena, la piedra escribe»); barra lateral translúcida en
  macOS; sello, firma, bienvenida con el icono y ficha en «Acerca de»; `.dmg` con fondo propio y sin
  licencia; `make iconos` y `make ventana-dmg`. · 2026-10-06
