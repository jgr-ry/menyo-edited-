//! Exporta a `menyooStuff/rvas.json` el mapa de direcciones que ya conoce el Menyoo DX12 oficial.
//!
//! El codigo fuente publico no trae ese mapa. Este plugin se lo pide al Menyoo oficial que tengas
//! instalado usando la funcion `lookup_rva` de su SDK de plugins, y lo deja en el formato
//! `rvas.json` que documenta el propio proyecto. Todo ocurre en tu PC.

use std::fmt::Write as _;
use std::path::PathBuf;

use menyoo_plugin_sdk::{PluginContext, define_menyoo_plugin};

/// Plantilla publica: aporta los nombres de las direcciones, con todos los valores a cero.
const PLANTILLA: &str = include_str!("../../../config/rvas.example.json");
/// Menos que esto significa que ese Menyoo no lleva mapa dentro.
const MINIMO: usize = 500;

/// `(seccion, nombre)` de cada direccion de la plantilla. Las categorias de piezas no son direcciones.
fn nombres() -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::with_capacity(1800);
    let mut seccion = "";
    for linea in PLANTILLA.lines() {
        let Some((clave, valor)) = linea.trim().split_once(':') else { continue };
        let clave = clave.trim().trim_matches('"');
        let valor = valor.trim();
        if valor.starts_with('{') || valor.starts_with('[') {
            seccion = clave;
        } else if valor.starts_with("\"0x") && matches!(seccion, "globals" | "offsets" | "hooks" | "functions" | "patches" | "hashes") {
            out.push((seccion, clave));
        }
    }
    out
}

/// `menyooStuff` del Menyoo que nos carga: la carpeta de encima de `plugins/`.
fn carpeta() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("MENYOO_DX12_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(d));
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        unsafe extern "system" {
            fn GetModuleHandleExW(flags: u32, addr: *const u16, out: *mut *mut core::ffi::c_void) -> i32;
            fn GetModuleFileNameW(h: *mut core::ffi::c_void, buf: *mut u16, len: u32) -> u32;
        }
        // FROM_ADDRESS (4) | UNCHANGED_REFCOUNT (2)
        let mut h = core::ptr::null_mut();
        let mut buf = vec![0u16; 1024];
        // SAFETY: `carpeta` es una direccion de este modulo y `buf` tiene la longitud indicada.
        let n = unsafe {
            if GetModuleHandleExW(6, carpeta as *const () as *const u16, &mut h) == 0 {
                return None;
            }
            GetModuleFileNameW(h, buf.as_mut_ptr(), buf.len() as u32)
        };
        let dll = PathBuf::from(std::ffi::OsString::from_wide(&buf[..n as usize]));
        return dll.parent()?.parent().map(PathBuf::from);
    }
    #[allow(unreachable_code)]
    None
}

fn a_json(datos: &[(&str, &str, u64)]) -> String {
    let mut s = String::from("{\n  \"schema_version\": 60,\n  \"notes\": \"Exportado del Menyoo DX12 oficial en este PC.\"");
    let mut actual = "";
    for (sec, nombre, valor) in datos {
        if *sec != actual {
            if !actual.is_empty() {
                s.push_str("\n  }");
            }
            let _ = write!(s, ",\n  \"{sec}\": {{");
            actual = sec;
        } else {
            s.push(',');
        }
        let _ = write!(s, "\n    \"{nombre}\": \"0x{valor:x}\"");
    }
    if !actual.is_empty() {
        s.push_str("\n  }");
    }
    s.push_str("\n}\n");
    s
}

fn on_init(ctx: PluginContext) -> Result<(), String> {
    let datos: Vec<_> = nombres()
        .into_iter()
        .filter_map(|(s, n)| ctx.lookup_rva(n).filter(|v| *v != 0).map(|v| (s, n, v)))
        .collect();
    if datos.len() < MINIMO {
        let msg = format!("Este Menyoo solo conoce {} direcciones: no lleva el mapa del juego.", datos.len());
        ctx.notify("Exportador", "Sin mapa", &msg);
        return Err(msg);
    }
    let destino = carpeta().ok_or("No se encuentra la carpeta menyooStuff")?.join("rvas.json");
    // Primero a un temporal: el instalador espera a `rvas.json` y nunca debe verlo a medias.
    let tmp = destino.with_extension("json.tmp");
    std::fs::write(&tmp, a_json(&datos))
        .and_then(|()| std::fs::rename(&tmp, &destino))
        .map_err(|e| format!("No se pudo escribir {}: {e}", destino.display()))?;
    ctx.notify("Exportador", "Mapa guardado", &format!("{} direcciones en rvas.json", datos.len()));
    Ok(())
}

define_menyoo_plugin! {
    name: "Exportador del mapa",
    version: "1.0.0",
    author: "Menyoo en español",
    description: "Guarda en rvas.json el mapa de direcciones del Menyoo oficial.",
    init: on_init,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_todos_los_nombres_de_la_plantilla() {
        let n = nombres();
        assert!(n.len() > 1600, "solo {}", n.len());
        assert!(n.contains(&("globals", "local_player_ped")));
        assert!(n.contains(&("hooks", "main_tick_callsite")));
        assert!(!n.iter().any(|(s, _)| *s == "veh_mod_categories"));
    }

    #[test]
    fn escribe_json_valido() {
        let j = a_json(&[("globals", "a", 16), ("globals", "b", 255), ("hooks", "c", 1)]);
        assert_eq!(j.matches('{').count(), j.matches('}').count());
        assert!(j.contains("\"a\": \"0x10\",") && j.contains("\"b\": \"0xff\"\n"));
    }
}
