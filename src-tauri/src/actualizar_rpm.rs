//! Actualizarse con el `.rpm` en un sistema con dnf (ADR 0042).
//!
//! El plugin del actualizador instala el `.rpm` con `pkexec rpm -U`. Desde Fedora 45, RPM 6.1
//! no instala un paquete firmado con una clave que no tiene dada de alta («NOKEY … does not
//! verify»), y quien instaló el `.rpm` que se baja de la web nunca la dio de alta: dnf se salta la
//! comprobación con un fichero suelto. La banda acababa en «error al instalar», y en la consola,
//! `sudo dnf update`, sí funcionaba (le pasó al cliente con la 1.1.4 en su Fedora KDE).
//!
//! Aquí la novedad se baja con el mismo plugin, que comprueba su firma de Tauri igual que siempre,
//! y se instala con `pkexec dnf install -y`: es lo que haría la consola con ese fichero, instala lo
//! que haga falta y deja la base de datos de dnf al día, así que después la ventana y la consola
//! se pueden alternar. El paquete no puede dar de alta su clave al instalarse: `rpmkeys --import`
//! falla dentro de la transacción (docs/trampas.md).

use std::sync::Mutex;

use tauri::ipc::Channel;
use tauri_plugin_updater::UpdaterExt;

use crate::Fallo;

/// Lo bajado y ya comprobado, hasta «Instalar y reiniciar».
#[derive(Default)]
pub struct Bajada(Mutex<Option<Vec<u8>>>);

/// Cuánto va bajado, como `Avance` en la interfaz.
#[derive(Clone, serde::Serialize)]
pub struct Avance {
    bytes: u64,
    /// 0 si no se sabe.
    total: u64,
}

/// Si la novedad se instala con dnf: Linux con el `.rpm`, dnf y pkexec. Con el `.rpm` en otro
/// sistema (openSUSE, con zypper), lo hace el plugin como antes.
pub fn con_dnf() -> bool {
    cfg!(target_os = "linux")
        && tauri::utils::platform::bundle_type() == Some(tauri::utils::config::BundleType::Rpm)
        && ["/usr/bin/dnf", "/usr/bin/pkexec"]
            .iter()
            .all(|r| std::path::Path::new(r).exists())
}

fn fallo(mensaje: impl ToString) -> Fallo {
    Fallo {
        mensaje: mensaje.to_string(),
        cancelado: false,
    }
}

/// Baja la versión nueva y comprueba su firma (lo hace el plugin), y la guarda para instalarla.
#[tauri::command]
pub async fn bajar_novedad_rpm(
    app: tauri::AppHandle,
    bajada: tauri::State<'_, Bajada>,
    avance: Channel<Avance>,
) -> Result<(), Fallo> {
    let novedad = app
        .updater()
        .map_err(fallo)?
        .check()
        .await
        .map_err(fallo)?
        .ok_or_else(|| fallo("no update"))?;
    let mut bytes = 0u64;
    let datos = novedad
        .download(
            |trozo, total| {
                bytes += trozo as u64;
                let _ = avance.send(Avance {
                    bytes,
                    total: total.unwrap_or(0),
                });
            },
            || {},
        )
        .await
        .map_err(fallo)?;
    *bajada.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(datos);
    Ok(())
}

/// Instala lo bajado con `pkexec dnf install -y` y reinicia Apolo. Si no se instala, lo dice
/// con la salida de dnf o de pkexec (126: se canceló la contraseña).
#[tauri::command]
pub async fn instalar_novedad_rpm(
    app: tauri::AppHandle,
    bajada: tauri::State<'_, Bajada>,
) -> Result<(), Fallo> {
    let datos = bajada
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .ok_or_else(|| fallo("nothing downloaded"))?;
    // pkexec espera a la contraseña y dnf tarda: fuera del hilo de las órdenes.
    let (datos, salida) = tauri::async_runtime::spawn_blocking(move || {
        let salida = instalar(&datos);
        (datos, salida)
    })
    .await
    .map_err(fallo)?;
    let salida = salida?;
    if !salida.success() {
        // Sin quitarla: «Instalar y reiniciar» vuelve a intentarlo sin bajarla otra vez.
        *bajada.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(datos);
        let quien = if salida.code() == Some(126) || salida.code() == Some(127) {
            "pkexec"
        } else {
            "dnf"
        };
        return Err(fallo(format!(
            "{quien} {}",
            salida.code().map_or("?".into(), |c| c.to_string())
        )));
    }
    app.restart()
}

/// Deja el paquete en una carpeta temporal, lo instala con `pkexec dnf install -y` y la borra.
fn instalar(datos: &[u8]) -> Result<std::process::ExitStatus, Fallo> {
    let carpeta = std::env::temp_dir().join(format!("apolo-novedad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&carpeta);
    std::fs::create_dir_all(&carpeta).map_err(fallo)?;
    let paquete = carpeta.join("apolo.rpm");
    let salida = std::fs::write(&paquete, datos)
        .map_err(fallo)
        .and_then(|()| {
            std::process::Command::new("pkexec")
                .args(["dnf", "install", "-y"])
                .arg(&paquete)
                .status()
                .map_err(fallo)
        });
    let _ = std::fs::remove_dir_all(&carpeta);
    salida
}
