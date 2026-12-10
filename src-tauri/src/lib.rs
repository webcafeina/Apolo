//! La aplicación de ventana: órdenes de Tauri sobre `apolo_servicio`.
//!
//! Aquí no hay lógica: cada orden llama a la función del servicio del mismo
//! nombre, igual que el servidor de desarrollo (`crates/dev`). Lo único propio
//! es el protocolo `apolo://`, por donde salen los píxeles (ADR 0013).

use std::path::PathBuf;
use std::sync::Arc;

use apolo_nucleo::Motor;
use apolo_nucleo::idioma::Idioma;
use apolo_nucleo::presets::PresetGuardado;
use apolo_nucleo::salida::{Ajuste, FormatoSalida};
use apolo_nucleo::vector::{AjusteVector, FormatoVector};
use apolo_nucleo::webp::{OpcionesWebp, Preset};
use apolo_servicio::{
    Ajustes, EstadoLote, Fallo, InfoImagen, Inicio, LoteEmpezado, PreferenciaIdioma, Recogida,
    Servicio, Vista, empaquetar_pixeles,
};
use tauri::State;
use tauri::http::{Response, StatusCode, header};

mod actualizar_rpm;
#[cfg(target_os = "macos")]
mod menu_macos;
#[cfg(target_os = "linux")]
mod ventana_linux;
#[cfg(target_os = "macos")]
mod ventana_macos;
#[cfg(windows)]
mod ventana_windows;

/// Si la ventana tiene vidrio detrás: el material de barra lateral en macOS (ventana_macos.rs), Mica en Windows 11 (ventana_windows.rs).
fn hay_vidrio() -> bool {
    #[cfg(target_os = "macos")]
    {
        ventana_macos::hay_vidrio()
    }
    #[cfg(windows)]
    {
        ventana_windows::hay_mica()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        false
    }
}

type Estado<'a> = State<'a, Arc<Servicio>>;

async fn bloqueante<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .expect("la tarea se cayó")
}

#[tauri::command]
fn inicio(s: Estado) -> Inicio {
    s.inicio()
}

/// En qué sistema corre la ventana y si tiene vidrio detrás (ADR 0016). La
/// interfaz lo pone en `<html data-sistema data-vidrio>` y el CSS cuelga de ahí.
#[derive(serde::Serialize)]
struct Plataforma {
    sistema: &'static str,
    vidrio: bool,
    /// macOS la está ejecutando desde una copia de solo lectura porque no se
    /// arrastró a Aplicaciones (App Translocation). Así no se puede actualizar
    /// sola: la interfaz pide moverla antes (ADR 0018).
    traslocada: bool,
    /// En macOS 26+, la interfaz puede pintar el vidrio del sistema en sus
    /// controles (`-apple-visual-effect`, ventana_macos.rs, ADR 0028).
    vidrio_controles: bool,
    /// En Linux con GNOME o KDE, la ventana va sin la barra del sistema y Apolo
    /// pinta la suya (ventana_linux.rs, ADR 0029 y 0031).
    barra_propia: bool,
    /// En Linux, los botones de la ventana, como `gtk-decoration-layout`.
    botones: String,
    /// En Linux con la barra propia en Wayland, si la interfaz redondea sus
    /// esquinas (hay marco de GTK y la ventana está suelta). Cambia con el
    /// evento `ventana:esquinas`.
    esquinas: bool,
    /// El gestor de paquetes que lleva Apolo, si no es el suyo: en Linux, el
    /// paquete del AUR deja `pacman` en `/usr/share/apolo/gestor` (ADR 0030); en
    /// Windows, el de Chocolatey deja `chocolatey` en un fichero `gestor` junto
    /// a `apolo-app.exe` (2026-11-27, como Esfinge). Entonces no se actualiza
    /// sola: en Arch, su actualizador haría `dpkg -i`; en Windows, el gestor se
    /// quedaría viendo una versión vieja.
    gestor: Option<String>,
    /// En Linux con el `.rpm` y dnf, la novedad se instala con dnf y no con el
    /// plugin, que usa `rpm -U` y en Fedora 45 falla sin la clave (ADR 0042).
    dnf: bool,
    /// En Linux, el escritorio: `gnome`, `kde` u `otro` (ventana_linux.rs, ADR
    /// 0031). La interfaz lo pone en `<html data-escritorio>`.
    escritorio: &'static str,
}

#[tauri::command]
fn plataforma() -> Plataforma {
    Plataforma {
        sistema: std::env::consts::OS,
        // macOS con el material de barra lateral, y Windows 11
        // con Mica, si se pudieron poner. Linux, opaca.
        vidrio: hay_vidrio(),
        traslocada: cfg!(target_os = "macos")
            && std::env::current_exe()
                .is_ok_and(|r| r.to_string_lossy().contains("/AppTranslocation/")),
        vidrio_controles: hay_vidrio_controles(),
        barra_propia: barra_propia(),
        botones: botones_ventana(),
        esquinas: esquinas(),
        gestor: gestor(),
        dnf: actualizar_rpm::con_dnf(),
        escritorio: escritorio(),
    }
}

fn escritorio() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        ventana_linux::escritorio()
    }
    #[cfg(not(target_os = "linux"))]
    {
        ""
    }
}

fn gestor() -> Option<String> {
    let ruta = if cfg!(target_os = "linux") {
        std::path::PathBuf::from("/usr/share/apolo/gestor")
    } else if cfg!(windows) {
        std::env::current_exe().ok()?.parent()?.join("gestor")
    } else {
        return None;
    };
    std::fs::read_to_string(ruta)
        .ok()
        .map(|g| g.trim().to_string())
        .filter(|g| !g.is_empty())
}

fn esquinas() -> bool {
    #[cfg(target_os = "linux")]
    {
        ventana_linux::esquinas()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn barra_propia() -> bool {
    #[cfg(target_os = "linux")]
    {
        ventana_linux::barra_propia()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

fn botones_ventana() -> String {
    #[cfg(target_os = "linux")]
    {
        ventana_linux::botones()
    }
    #[cfg(not(target_os = "linux"))]
    {
        String::new()
    }
}

fn hay_vidrio_controles() -> bool {
    #[cfg(target_os = "macos")]
    {
        ventana_macos::hay_vidrio_web()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[tauri::command]
fn motores() -> Vec<Motor> {
    apolo_nucleo::motores()
}

#[tauri::command]
async fn abrir(s: Estado<'_>, ruta: PathBuf) -> Result<InfoImagen, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.abrir_ruta(&ruta)).await
}

#[tauri::command]
fn cerrar(s: Estado, id: u64) {
    s.cerrar(id)
}

#[tauri::command]
async fn codificar(
    s: Estado<'_>,
    id: u64,
    ajuste: Ajuste,
    lado: u8,
    generacion: u64,
) -> Result<Vista, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.codificar(id, &ajuste, lado, generacion)).await
}

/// Las medidas de la pérdida de un lado (ADR 0022). Tarda: va aparte de la
/// vista previa, para no retrasarla.
#[tauri::command]
async fn medir(
    s: Estado<'_>,
    id: u64,
    lado: u8,
    generacion: u64,
) -> Result<apolo_nucleo::medir::Medidas, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.medir(id, lado, generacion)).await
}

#[tauri::command]
async fn exportar(
    s: Estado<'_>,
    id: u64,
    ajuste: Ajuste,
    lado: u8,
    ruta: PathBuf,
) -> Result<usize, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.exportar(id, &ajuste, lado, &ruta)).await
}

#[tauri::command]
fn nombre_salida(s: Estado, id: u64, formato: FormatoSalida) -> Result<String, Fallo> {
    s.nombre_salida(id, formato)
}

/// Vectoriza una imagen abierta (ADR 0039): la vista previa, con su nota.
#[tauri::command]
async fn vectorizar(
    s: Estado<'_>,
    id: u64,
    ajuste: AjusteVector,
    generacion: u64,
) -> Result<apolo_servicio::VistaVector, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.vectorizar(id, &ajuste, generacion)).await
}

#[tauri::command]
async fn medir_vector(s: Estado<'_>, id: u64) -> Result<apolo_nucleo::medir::Medidas, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.medir_vector(id)).await
}

#[tauri::command]
async fn exportar_vector(
    s: Estado<'_>,
    id: u64,
    formato: FormatoVector,
    ajuste: AjusteVector,
    ruta: PathBuf,
) -> Result<usize, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.exportar_vector(id, formato, &ajuste, &ruta)).await
}

#[tauri::command]
async fn contornos_vector(
    s: Estado<'_>,
    id: u64,
) -> Result<apolo_nucleo::vector::Contornos, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.contornos_vector(id)).await
}

#[tauri::command]
fn nombre_salida_vector(s: Estado, id: u64, formato: FormatoVector) -> Result<String, Fallo> {
    s.nombre_salida_vector(id, formato)
}

#[tauri::command]
fn aplicar_preset(opciones: OpcionesWebp, preset: Preset) -> OpcionesWebp {
    apolo_servicio::aplicar_preset_cwebp(&opciones, preset)
}

#[tauri::command]
fn nivel_sin_perdida(opciones: OpcionesWebp, nivel: i32) -> Result<OpcionesWebp, Fallo> {
    apolo_servicio::nivel_sin_perdida(&opciones, nivel)
}

#[tauri::command]
fn leer_orden(texto: String, base: Ajuste) -> Result<Ajuste, Fallo> {
    apolo_servicio::leer_orden(&texto, &base)
}

#[tauri::command]
fn orden_opciones(ajuste: Ajuste) -> String {
    apolo_servicio::orden_opciones(&ajuste)
}

#[tauri::command]
fn presets(s: Estado) -> Vec<PresetGuardado> {
    s.presets()
}

#[tauri::command]
fn guardar_preset(s: Estado, preset: PresetGuardado) -> Result<Vec<PresetGuardado>, Fallo> {
    s.guardar_preset(&preset)
}

#[tauri::command]
fn borrar_preset(s: Estado, nombre: String) -> Result<Vec<PresetGuardado>, Fallo> {
    s.borrar_preset(&nombre)
}

#[tauri::command]
async fn recoger_lote(entradas: Vec<String>) -> Recogida {
    bloqueante(move || apolo_servicio::recoger_lote(&entradas)).await
}

#[tauri::command]
async fn empezar_lote(
    s: Estado<'_>,
    entradas: Vec<String>,
    ajustes: Vec<Ajuste>,
    solo_mas_ligero: bool,
    medir: bool,
    salida: String,
) -> Result<LoteEmpezado, Fallo> {
    let s = s.inner().clone();
    bloqueante(move || s.empezar_lote(&entradas, &ajustes, solo_mas_ligero, medir, &salida)).await
}

#[tauri::command]
fn estado_lote(s: Estado, id: u64, desde: usize) -> Result<EstadoLote, Fallo> {
    s.estado_lote(id, desde)
}

#[tauri::command]
fn cancelar_lote(s: Estado, id: u64) {
    s.cancelar_lote(id)
}

#[tauri::command]
fn ajustes(s: Estado) -> Ajustes {
    s.ajustes()
}

#[tauri::command]
fn buscar_actualizaciones(s: Estado, si: bool) -> Ajustes {
    s.buscar_actualizaciones(si)
}

/// «Idioma» en Ajustes › General (ADR 0025): lo guarda y lo pone en el
/// núcleo. Devuelve el que sale de verdad, para que la interfaz cambie al mismo.
/// En macOS rehace el menú de la aplicación en el idioma nuevo.
#[tauri::command]
fn poner_idioma(app: tauri::AppHandle, s: Estado, idioma: PreferenciaIdioma) -> Idioma {
    let i = s.poner_idioma(idioma);
    #[cfg(target_os = "macos")]
    if let Ok(menu) = menu_macos::crear(&app) {
        let _ = app.set_menu(menu);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
    i
}

#[tauri::command]
fn reservar_comprobacion(s: Estado, forzar: bool) -> bool {
    s.reservar_comprobacion(forzar)
}

/// Ajustes › Agentes (ADR 0023): la versión, la ruta de `apolo-mcp` y lo que se
/// copia para cada agente.
#[tauri::command]
fn agentes() -> apolo_servicio::agentes::Agentes {
    apolo_servicio::agentes::de_esta()
}

/// El `.mcpb` para Claude Desktop, en Descargas. Devuelve dónde ha quedado.
#[tauri::command]
async fn crear_mcpb() -> Result<String, Fallo> {
    bloqueante(|| {
        apolo_mcpb::crear_en(&apolo_mcpb::carpeta_descargas())
            .map(|r| r.display().to_string())
            .map_err(|mensaje| Fallo {
                mensaje,
                cancelado: false,
            })
    })
    .await
}

/// `apolo://localhost/original/<id>?enderezar=1`, `…/resultado/<id>?lado=1`,
/// `…/mapa/<id>?lado=1&tipo=estructura` (ADR 0022), y los de vectorizar
/// (ADR 0039): `…/vector/<id>` (la vista previa del dibujo),
/// `…/vector-referencia/<id>` (lo que recibió el motor, del mismo tamaño),
/// `…/vector-contornos/<id>` (trazados y nodos) y
/// `…/vector-mapa/<id>?tipo=estructura`: ancho
/// y alto en u32 little-endian y el RGBA detrás. En Windows llega como
/// `http://apolo.localhost/…`; la ruta es la misma.
fn pixeles(s: &Servicio, ruta: &str, consulta: Option<&str>) -> Result<Vec<u8>, Fallo> {
    let partes: Vec<&str> = ruta.trim_matches('/').split('/').collect();
    let id = || -> Result<u64, Fallo> {
        partes
            .get(1)
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| Fallo {
                mensaje: apolo_nucleo::trs!("Ruta no válida", "Invalid path").into(),
                cancelado: false,
            })
    };
    match partes.first() {
        Some(&"original") => {
            let enderezar = consulta.is_some_and(|q| q.split('&').any(|p| p == "enderezar=1"));
            s.pixeles_original(id()?, enderezar).map(empaquetar_pixeles)
        }
        Some(&"resultado") => {
            let lado = consulta.is_some_and(|q| q.split('&').any(|p| p == "lado=1")) as u8;
            s.pixeles_resultado(id()?, lado).map(empaquetar_pixeles)
        }
        Some(&"mapa") => {
            let tiene = |x: &str| consulta.is_some_and(|q| q.split('&').any(|p| p == x));
            let tipo = if tiene("tipo=estructura") {
                apolo_nucleo::medir::TipoMapa::Estructura
            } else {
                apolo_nucleo::medir::TipoMapa::Diferencia
            };
            s.pixeles_mapa(id()?, tiene("lado=1") as u8, tipo)
                .map(empaquetar_pixeles)
        }
        Some(&"vector") => s.pixeles_vector(id()?).map(empaquetar_pixeles),
        Some(&"vector-referencia") => s.pixeles_referencia_vector(id()?).map(empaquetar_pixeles),
        Some(&"vector-contornos") => s.pixeles_contornos_vector(id()?).map(empaquetar_pixeles),
        Some(&"vector-mapa") => {
            let estructura = consulta.is_some_and(|q| q.split('&').any(|p| p == "tipo=estructura"));
            let tipo = if estructura {
                apolo_nucleo::medir::TipoMapa::Estructura
            } else {
                apolo_nucleo::medir::TipoMapa::Diferencia
            };
            s.pixeles_mapa_vector(id()?, tipo).map(empaquetar_pixeles)
        }
        _ => Err(Fallo {
            mensaje: apolo_nucleo::trs!("Ruta no válida", "Invalid path").into(),
            cancelado: false,
        }),
    }
}

pub fn arrancar() {
    apolo_nucleo::memoria::preparar();
    let constructor = tauri::Builder::default();
    // En macOS, el menú de la aplicación en el idioma de Apolo: el de Tauri va
    // en inglés. Se hace al arrancar, con el idioma de los ajustes ya puesto.
    #[cfg(target_os = "macos")]
    let constructor = constructor.menu(menu_macos::crear);
    constructor
        .plugin(tauri_plugin_dialog::init())
        // Actualizarse desde la propia aplicación (ADR 0018): el plugin baja el
        // instalador de la Release, comprueba su firma y lo instala; `process`
        // reinicia después.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(actualizar_rpm::Bajada::default())
        .plugin(tauri_plugin_process::init())
        // «Mostrar en la carpeta» al acabar un lote.
        .plugin(tauri_plugin_opener::init())
        // En Windows, la ventana se crea aquí: sin marco y con Mica (ADR 0027).
        // En macOS, se le pone el vidrio (ADR 0028). En Linux, se crea aquí,
        // sin la barra del sistema en GNOME y KDE (ADR 0029 y 0031).
        .setup(|_app| {
            #[cfg(windows)]
            ventana_windows::crear(_app)?;
            #[cfg(target_os = "macos")]
            ventana_macos::poner_vidrio(_app);
            #[cfg(target_os = "linux")]
            ventana_linux::crear(_app)?;
            Ok(())
        })
        .manage({
            // El idioma de los ajustes, para los mensajes de Rust (ADR 0025).
            let s = Servicio::con_carpeta_por_defecto();
            s.aplicar_idioma();
            Arc::new(s)
        })
        .register_asynchronous_uri_scheme_protocol("apolo", |ctx, peticion, respuesta| {
            use tauri::Manager;
            let s = ctx.app_handle().state::<Arc<Servicio>>().inner().clone();
            let ruta = peticion.uri().path().to_string();
            let consulta = peticion.uri().query().map(String::from);
            std::thread::spawn(move || {
                let r = match pixeles(&s, &ruta, consulta.as_deref()) {
                    Ok(datos) => Response::builder()
                        .header(header::CONTENT_TYPE, "application/octet-stream")
                        .header(header::CACHE_CONTROL, "no-store")
                        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                        .body(datos),
                    Err(f) => Response::builder()
                        .status(StatusCode::NOT_FOUND)
                        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                        .body(f.mensaje.into_bytes()),
                };
                respuesta.respond(r.expect("respuesta bien formada"));
            });
        })
        .invoke_handler(tauri::generate_handler![
            inicio,
            plataforma,
            motores,
            abrir,
            cerrar,
            codificar,
            medir,
            exportar,
            nombre_salida,
            vectorizar,
            medir_vector,
            contornos_vector,
            exportar_vector,
            nombre_salida_vector,
            aplicar_preset,
            nivel_sin_perdida,
            leer_orden,
            orden_opciones,
            presets,
            guardar_preset,
            borrar_preset,
            ajustes,
            buscar_actualizaciones,
            poner_idioma,
            reservar_comprobacion,
            recoger_lote,
            empezar_lote,
            estado_lote,
            cancelar_lote,
            agentes,
            crear_mcpb,
            actualizar_rpm::bajar_novedad_rpm,
            actualizar_rpm::instalar_novedad_rpm
        ])
        .run(tauri::generate_context!())
        .expect("No se pudo arrancar Apolo");
}
