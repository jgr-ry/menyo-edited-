//! Consigue el mapa de direcciones sin salir del juego.
//!
//! La pestana Mods de Tequila copia archivos pero no ejecuta instaladores, asi que el menu sabe hacer lo
//! mismo que `Instalar.cmd`: busca el ZIP oficial de Menyoo que el usuario haya descargado, abre unos
//! segundos su `menyoo-preview.exe` con el plugin exportador y recoge el `rvas.json` que escribe.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

pub const PAGINA_OFICIAL: &str = "https://github.com/joeplenty/menyoo-dx12/releases/latest";
const EXPORTADOR: &str = "exportador_mapa.dll";
const MINIMO: usize = 500;
/// Mas de lo que ocupa cualquier archivo del paquete oficial que interese.
const TOPE: u64 = 96 * 1024 * 1024;

static EN_MARCHA: AtomicBool = AtomicBool::new(false);

#[derive(Debug, PartialEq, Eq)]
pub enum Inicio {
    /// Ya se esta leyendo.
    EnMarcha,
    /// Ha empezado; el resultado llega como aviso.
    Empieza,
    /// No hay ZIP oficial en Descargas ni en el escritorio.
    FaltaZip,
    /// El paquete se instalo sin el exportador.
    FaltaExportador,
}

fn es_zip_oficial(nombre: &str) -> bool {
    let n = nombre.to_ascii_lowercase();
    n.starts_with("menyoo-dx12-v") && n.contains("-windows-x64") && n.ends_with(".zip")
}

/// El ZIP oficial mas reciente de `carpetas`.
fn buscar_zip(carpetas: &[PathBuf]) -> Option<PathBuf> {
    carpetas
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .filter(|e| es_zip_oficial(&e.file_name().to_string_lossy()))
        .filter_map(|e| Some((e.metadata().ok().filter(|m| m.is_file())?.modified().unwrap_or(SystemTime::UNIX_EPOCH), e.path())))
        .max()
        .map(|(_, p)| p)
}

/// Lo que se saca del ZIP, con su sitio en la carpeta de destino.
fn interesa(nombre: &str) -> Option<PathBuf> {
    let n = nombre.replace('\\', "/");
    let bajo = n.to_ascii_lowercase();
    let fin = |s: &str| bajo == s || bajo.ends_with(&format!("/{s}"));
    if fin("menyoo-preview.exe") {
        return Some("menyoo-preview.exe".into());
    }
    if fin("menyoostuff/names.json") {
        return Some("names.json".into());
    }
    // Solo el nombre del archivo, comprobado: la ruta del ZIP no decide donde se escribe.
    let (dir, archivo) = n.rsplit_once('/')?;
    let dir = dir.to_ascii_lowercase();
    let limpio = !archivo.is_empty()
        && !archivo.starts_with('.')
        && archivo.bytes().all(|b| b.is_ascii_alphanumeric() || b"._- ".contains(&b));
    ((dir == "menyoostuff/cards" || dir.ends_with("/menyoostuff/cards")) && limpio)
        .then(|| Path::new("Cards").join(archivo))
}

fn inflar(datos: &[u8], tam: usize) -> Option<Vec<u8>> {
    let mut sale = vec![0u8; tam];
    let mut z = zlib_rs::Inflate::new(false, 15);
    let (mut i, mut o) = (0, 0);
    loop {
        match z.decompress(&datos[i..], &mut sale[o..], zlib_rs::InflateFlush::NoFlush) {
            Ok(zlib_rs::Status::StreamEnd) => return (z.total_out() as usize == tam).then_some(sale),
            Ok(zlib_rs::Status::Ok) => {
                let (ni, no) = (z.total_in() as usize, z.total_out() as usize);
                if (ni, no) == (i, o) {
                    return None;
                }
                (i, o) = (ni, no);
            }
            _ => return None,
        }
    }
}

/// Saca del ZIP lo que [`interesa`]. Devuelve cuantos archivos.
fn sacar(zip: &Path, destino: &Path) -> Result<usize, String> {
    let mal = || "El ZIP oficial está dañado. Vuelve a descargarlo.".to_owned();
    let mut f = std::fs::File::open(zip).map_err(|e| e.to_string())?;
    let largo = f.metadata().map_err(|e| e.to_string())?.len();
    let cola = largo.min(66_000);
    let mut fin = vec![0u8; cola as usize];
    f.seek(SeekFrom::Start(largo - cola)).and_then(|_| f.read_exact(&mut fin)).map_err(|_| mal())?;
    let eocd = fin.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or_else(mal)?;
    let u16_ = |b: &[u8], n: usize| b.get(n..n + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize);
    let u32_ = |b: &[u8], n: usize| b.get(n..n + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]) as u64);
    let (tam, desde) = (u32_(&fin, eocd + 12).ok_or_else(mal)?, u32_(&fin, eocd + 16).ok_or_else(mal)?);
    if desde + tam > largo || tam > TOPE {
        return Err(mal());
    }
    let mut indice = vec![0u8; tam as usize];
    f.seek(SeekFrom::Start(desde)).and_then(|_| f.read_exact(&mut indice)).map_err(|_| mal())?;

    let (mut p, mut hechos) = (0usize, 0usize);
    while indice.get(p..p + 4) == Some(b"PK\x01\x02") {
        let campo = |n| u16_(&indice, p + n).ok_or_else(mal);
        let largo32 = |n| u32_(&indice, p + n).ok_or_else(mal);
        let (metodo, comp, sin, sitio) = (campo(10)?, largo32(20)?, largo32(24)?, largo32(42)?);
        let (n, x, c) = (campo(28)?, campo(30)?, campo(32)?);
        let nombre = String::from_utf8_lossy(indice.get(p + 46..p + 46 + n).ok_or_else(mal)?).into_owned();
        p += 46 + n + x + c;
        let Some(rel) = interesa(&nombre) else { continue };
        if comp > TOPE || sin > TOPE {
            return Err(mal());
        }
        let mut cab = [0u8; 30];
        f.seek(SeekFrom::Start(sitio)).and_then(|_| f.read_exact(&mut cab)).map_err(|_| mal())?;
        let salto = u16_(&cab, 26).unwrap_or(0) + u16_(&cab, 28).unwrap_or(0);
        let mut datos = vec![0u8; comp as usize];
        f.seek(SeekFrom::Current(salto as i64)).and_then(|_| f.read_exact(&mut datos)).map_err(|_| mal())?;
        let datos = match metodo {
            0 => datos,
            8 => inflar(&datos, sin as usize).ok_or_else(mal)?,
            _ => return Err(mal()),
        };
        let ruta = destino.join(rel);
        std::fs::create_dir_all(ruta.parent().unwrap_or(destino))
            .and_then(|()| std::fs::write(&ruta, datos))
            .map_err(|e| e.to_string())?;
        hechos += 1;
    }
    Ok(hechos)
}

fn direcciones(rvas: &Path) -> usize {
    std::fs::read_to_string(rvas).map_or(0, |t| {
        t.split('"').filter(|v| v.strip_prefix("0x").is_some_and(|h| h.trim_start_matches('0') != "")).count()
    })
}

fn leer(zip: &Path, stuff: &Path, tmp: &Path) -> Result<usize, String> {
    sacar(zip, tmp)?;
    let exe = tmp.join("menyoo-preview.exe");
    if !exe.is_file() {
        return Err("Ese ZIP no es el paquete oficial completo.".into());
    }
    let datos = tmp.join("datos");
    std::fs::create_dir_all(datos.join("plugins"))
        .and_then(|()| std::fs::copy(stuff.join(EXPORTADOR), datos.join("plugins").join(EXPORTADOR)))
        .map_err(|e| e.to_string())?;
    let mut proceso = std::process::Command::new(&exe)
        .current_dir(tmp)
        .env("MENYOO_DX12_DIR", &datos)
        .spawn()
        .map_err(|e| format!("No se ha podido abrir el Menyoo oficial: {e}"))?;
    let hecho = datos.join("rvas.json");
    for _ in 0..80 {
        std::thread::sleep(Duration::from_millis(500));
        if hecho.is_file() || matches!(proceso.try_wait(), Ok(Some(_))) {
            break;
        }
    }
    let _ = proceso.kill();
    let _ = proceso.wait();
    let n = direcciones(&hecho);
    if n < MINIMO {
        return Err("El Menyoo oficial no ha dado el mapa. Prueba con su última versión.".into());
    }
    // Los nombres primero: el mapa es lo que da el resto por bueno.
    let _ = std::fs::copy(tmp.join("names.json"), stuff.join("names.json"));
    if let Ok(fichas) = std::fs::read_dir(tmp.join("Cards")) {
        let _ = std::fs::create_dir_all(stuff.join("Cards"));
        for f in fichas.flatten() {
            let _ = std::fs::copy(f.path(), stuff.join("Cards").join(f.file_name()));
        }
    }
    std::fs::copy(&hecho, stuff.join("rvas.json")).map_err(|e| e.to_string())?;
    Ok(n)
}

/// Descargas, este donde este: mucha gente la tiene en otro disco.
fn descargas() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Downloads, SHGetKnownFolderPath};
    let mut p: *mut u16 = std::ptr::null_mut();
    // SAFETY: si va bien, `p` es una cadena terminada en cero que hay que liberar; si no, nulo.
    unsafe {
        let hr = SHGetKnownFolderPath(&FOLDERID_Downloads, 0, std::ptr::null_mut(), &mut p);
        let ruta = (hr >= 0 && !p.is_null()).then(|| {
            let n = (0..).take_while(|&i| *p.add(i) != 0).count();
            PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n)))
        });
        CoTaskMemFree(p.cast());
        ruta
    }
}

/// Lo que hace el boton del menu.
pub fn obtener(stuff: &Path) -> Inicio {
    if EN_MARCHA.load(Ordering::Acquire) {
        return Inicio::EnMarcha;
    }
    if !stuff.join(EXPORTADOR).is_file() {
        return Inicio::FaltaExportador;
    }
    let mut carpetas = vec![stuff.to_owned()];
    carpetas.extend(descargas());
    if let Some(casa) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        carpetas.extend([casa.join("Downloads"), casa.join("Desktop")]);
    }
    let Some(zip) = buscar_zip(&carpetas) else { return Inicio::FaltaZip };
    let stuff = stuff.to_owned();
    EN_MARCHA.store(true, Ordering::Release);
    let hilo = std::thread::Builder::new().name("menyoo-mapa".into()).spawn(move || {
        let tmp = std::env::temp_dir().join(format!("menyoo-es-{}", std::process::id()));
        let r = leer(&zip, &stuff, &tmp);
        let _ = std::fs::remove_dir_all(&tmp);
        let (asunto, texto) = match r {
            Ok(n) => ("Listo".to_owned(), format!("{n} direcciones guardadas. Cierra el juego y vuelve a abrirlo.")),
            Err(e) => ("No se ha podido".to_owned(), e),
        };
        crate::plugins::avisar("Mapa del juego", &asunto, &texto);
        EN_MARCHA.store(false, Ordering::Release);
    });
    if hilo.is_err() {
        EN_MARCHA.store(false, Ordering::Release);
        return Inicio::FaltaExportador;
    }
    Inicio::Empieza
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn zip(archivos: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let (mut v, mut indice) = (Vec::new(), Vec::new());
        for (nombre, datos, comprimir) in archivos {
            let cuerpo = if *comprimir {
                let mut b = vec![0u8; zlib_rs::compress_bound(datos.len())];
                let (z, _) = zlib_rs::compress_slice(&mut b, datos, zlib_rs::DeflateConfig::new(6));
                z[2..z.len() - 4].to_vec()
            } else {
                datos.to_vec()
            };
            let metodo: u16 = if *comprimir { 8 } else { 0 };
            let sitio = v.len() as u32;
            v.extend(b"PK\x03\x04\x14\0\0\0");
            v.extend(metodo.to_le_bytes());
            v.extend([0; 8]);
            v.extend((cuerpo.len() as u32).to_le_bytes());
            v.extend((datos.len() as u32).to_le_bytes());
            v.extend((nombre.len() as u16).to_le_bytes());
            v.extend([0; 2]);
            v.extend(nombre.as_bytes());
            v.extend(&cuerpo);
            indice.extend(b"PK\x01\x02\x14\0\x14\0\0\0");
            indice.extend(metodo.to_le_bytes());
            indice.extend([0; 8]);
            indice.extend((cuerpo.len() as u32).to_le_bytes());
            indice.extend((datos.len() as u32).to_le_bytes());
            indice.extend((nombre.len() as u16).to_le_bytes());
            indice.extend([0; 12]);
            indice.extend(sitio.to_le_bytes());
            indice.extend(nombre.as_bytes());
        }
        let desde = v.len() as u32;
        v.extend(&indice);
        v.extend(b"PK\x05\x06\0\0\0\0");
        v.extend([0; 4]);
        v.extend((indice.len() as u32).to_le_bytes());
        v.extend(desde.to_le_bytes());
        v.extend([0; 2]);
        v
    }

    #[test]
    fn saca_del_zip_oficial_solo_lo_que_hace_falta() {
        let dir = std::env::temp_dir().join(format!("menyoo_mapa_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let largo = b"nombres ".repeat(5000);
        let z = zip(&[
            ("Menyoo/menyoo-preview.exe", b"MZ", false),
            ("Menyoo/menyooStuff/names.json", &largo, true),
            ("Menyoo/menyooStuff/Cards/coche.png", b"png", true),
            ("Menyoo/menyooStuff/Cards/../../../fuera.txt", b"no", false),
            ("Menyoo/dxgi.dll", b"no", false),
        ]);
        let ruta = dir.join("Menyoo-DX12-v9.9.9-Windows-x64.zip");
        std::fs::write(&ruta, &z).unwrap();
        assert_eq!(buscar_zip(std::slice::from_ref(&dir)), Some(ruta.clone()));
        let sale = dir.join("sale");
        assert_eq!(sacar(&ruta, &sale), Ok(3));
        assert_eq!(std::fs::read(sale.join("names.json")).unwrap(), largo);
        assert!(sale.join("Cards/coche.png").is_file() && !sale.join("dxgi.dll").exists());
        std::fs::write(&ruta, &z[..z.len() / 2]).unwrap();
        assert!(sacar(&ruta, &sale).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
