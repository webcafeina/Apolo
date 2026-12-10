# ADR 0042 — En Fedora, la ventana instala la actualización con dnf

**Fecha:** 2026-12-10 · **Estado:** hecha y vista en la Fedora KDE del cliente; sin publicar

## Contexto

El cliente actualizó a la 1.1.4 desde la ventana en todos sus sistemas menos en Fedora KDE: la banda dio
«error al instalar», y en la consola `sudo dnf update --refresh` sí la instaló. Pidió que quien instale el
`.rpm` de la web pueda actualizar desde la ventana con normalidad, y alternar con `dnf` en la consola, como
en el resto de sistemas (ADR 0040).

La causa, reproducida en contenedores de Fedora 42, 43, 44 y 45 con los `.rpm` de la 1.1.3 y la 1.1.4:

- El plugin del actualizador instala el `.rpm` con `pkexec rpm -U` (y, si falla, con `kdialog`/`zenity` y
  `sudo`).
- **RPM 6.1 (Fedora 45) no instala un paquete firmado con una clave que no tiene dada de alta**: «NOKEY …
  does not verify», salida 2. RPM 4.20 y 6.0 (Fedora 42 a 44) avisan e instalan. Por eso la 1.1.3 se vio
  actualizando en Fedora y la 1.1.4 no.
- Quien instala el `.rpm` suelto (`dnf install ./Apolo.rpm`, Discover, doble clic) no da de alta la clave:
  dnf se salta la comprobación con un fichero de la línea de órdenes. La clave entra con el primer `dnf`
  contra el repositorio que pone el paquete, y desde entonces la ventana ya funciona: le pasa una vez.
- Quien instaló con las dos líneas del repositorio de la web no lo sufre.

## Decisión

En Linux con el `.rpm` (`bundle_type()`), `/usr/bin/dnf` y `/usr/bin/pkexec`, la novedad no la instala el
plugin. El mismo plugin la baja y comprueba su firma de Tauri, desde Rust (`bajar_novedad_rpm`), y Apolo la
instala con **`pkexec dnf install -y <paquete>`** y se reinicia (`instalar_novedad_rpm`,
`src-tauri/src/actualizar_rpm.rs`). La interfaz lo sabe por `plataforma().dnf`.

- Es lo que haría la consola con ese fichero: dnf resuelve dependencias, registra la transacción en su
  historial y, si carga el repositorio de Apolo, da de alta su clave. Ventana y consola se alternan sin más.
- La autenticidad la sigue dando la firma del actualizador (minisign, ADR 0018), comprobada antes de instalar.
- Pide la contraseña una vez, como antes. Si se cancela (`pkexec` 126/127) o dnf falla, la banda lo dice y
  «Instalar y reiniciar» lo vuelve a intentar sin bajarla otra vez.
- Con el `.rpm` sin dnf (openSUSE) sigue el plugin con `rpm -U`; RPM 4.20 de openSUSE avisa e instala.

## Alternativas descartadas

- **Que el paquete dé de alta su clave al instalarse.** Era lo evidente. `rpmkeys --import` en `%post` falla
  dentro de la transacción (el anillo es `rpmdb`); probado con un paquete de prueba en Fedora 45.
- **Que la banda mande a Discover o a `sudo dnf upgrade`, como con el AUR** (ADR 0030). Más sencillo, pero se
  pierde actualizar con un clic, que es lo que pidió el cliente.
- **Importar la clave con un `pkexec` aparte antes del plugin.** Dos contraseñas la primera vez.
- **`rpm -U --nosignature`.** Igual de seguro por la firma de Tauri, pero el plugin no deja pasar argumentos a
  `rpm`, y con dnf la consola ve la transacción en su historial.

## Consecuencias

- El arreglo vale desde la versión que lo lleve: quien tenga la 1.1.4 en Fedora 45 con el `.rpm` suelto y sin
  la clave verá el error una vez más, al actualizar a la siguiente (la instala la 1.1.4). Se arregla con
  `sudo dnf upgrade --refresh`, que da de alta la clave.
- `dnf install` puede tardar un poco más que `rpm -U` si tiene que refrescar los metadatos de los repositorios.
- Dos órdenes nuevas de Tauri, `bajar_novedad_rpm` e `instalar_novedad_rpm`, solo para este caso.

## Verificación

- **Comprobado** en contenedores (`docker run fedora:42/43/44/45`): `rpm -U` de la 1.1.4 sobre la 1.1.3 falla
  solo en la 45; con la clave dada de alta, instala; `dnf install -y` del fichero sobre la 1.1.3 instala en la
  45 sin la clave (3 s, con los metadatos ya bajados), y `dnf upgrade --refresh` después va bien;
  `rpmkeys --import` en `%post` falla.
- **Visto por el cliente** el 2026-12-10 en su Fedora KDE (ARM): desinstaló Apolo, quitó la clave
  (`rpmkeys --delete ca21cd7ab7fa57fc`), instaló con doble clic en Discover una compilación de prueba con el
  cambio y el número 1.1.3 (rama `prueba-rpm-dnf`, run 48511714004), «Buscar ahora» le ofreció la 1.1.4 y se
  instaló bien desde la banda.
- **Sin ver**: Fedora x86_64 y openSUSE (que sigue con el plugin); ni el caso de cancelar la contraseña.
