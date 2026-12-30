//! Mando a traves de `GameInput`, para Tequila y los demas recompiladores de su familia.
//!
//! Esos programas abren los mandos (SDL, HID) antes de cargar los mods, asi que los ganchos normales
//! de la DLL llegan tarde: un DualSense no se ve, y lo que se pulsa en el menu tambien lo hace el juego.
//! Pero todos entregan el mando ya unificado al juego por su propio `GameInputCreate`, y admiten que un
//! mod sustituya los metodos de las interfaces que devuelve. Aqui se sustituyen tres, los que leen el
//! estado del mando y las teclas: el menu ve lo mismo que veria el juego, y mientras esta abierto el
//! juego no recibe lo que es para el menu.
//!
//! La importacion de `GameInput.dll` se busca en la cabecera de la imagen del juego. Tequila nativo deja
//! la tabla original; el clasico la conserva, pero la cabecera apunta a su fila final, vacia.

use std::ffi::c_void;
use std::sync::Once;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use crate::trainer::safe_read;

const MANDO: u32 = 0x4_0000;
const FILA: usize = 20;
/// Botones que tambien tiene Menyoo, con sus mismos numeros.
const BOTONES: u32 = 0x3FFF;

/// `GameInputGamepadState`.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Estado {
    pub botones: u32,
    pub lt: f32,
    pub rt: f32,
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
}

/// `GameInputKeyState`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Tecla {
    codigo: u32,
    caracter: u32,
    vk: u8,
    muerta: bool,
}

type Crear = unsafe extern "system" fn(*mut usize) -> i32;
type LecturaActual = unsafe extern "system" fn(usize, u32, usize, *mut usize) -> i32;
type Soltar = unsafe extern "system" fn(usize) -> u32;
type Secuencia = unsafe extern "system" fn(usize, u32) -> u64;
type LeerMando = unsafe extern "system" fn(usize, *mut Estado) -> bool;
type LeerTeclas = unsafe extern "system" fn(usize, u32, *mut Tecla) -> u32;

static ORIG_MANDO: AtomicUsize = AtomicUsize::new(0);
static ORIG_TECLAS: AtomicUsize = AtomicUsize::new(0);
static PUESTO: AtomicBool = AtomicBool::new(false);

/// Se lee por aqui el mando del juego.
pub fn activo() -> bool {
    PUESTO.load(Ordering::Acquire)
}

// ---------- Buscar la importacion ----------

fn nombre_en(base: usize, rva: u32, tam: u32) -> Option<String> {
    if rva == 0 || rva >= tam {
        return None;
    }
    let mut s = String::new();
    for i in 0..64 {
        match safe_read::<u8>(base + rva as usize + i)? {
            0 => return (!s.is_empty()).then_some(s),
            c if c.is_ascii_graphic() => s.push(c as char),
            _ => return None,
        }
    }
    None
}

/// Direccion de la ranura de `GameInput.dll` #1 en la imagen cargada en `base`.
pub(crate) fn buscar_ranura(base: usize) -> Option<usize> {
    if safe_read::<u16>(base)? != 0x5A4D {
        return None;
    }
    let pe = base + safe_read::<u32>(base + 0x3C)? as usize;
    if safe_read::<u32>(pe)? != 0x4550 || safe_read::<u16>(pe + 24)? != 0x20B {
        return None;
    }
    let tam = safe_read::<u32>(pe + 24 + 56)?;
    let tabla = safe_read::<u32>(pe + 24 + 120)?;
    if tabla == 0 || tabla >= tam {
        return None;
    }
    let ranura = |fila: usize| -> Option<Option<usize>> {
        let campo = |n: usize| safe_read::<u32>(fila + n);
        let nombre = nombre_en(base, campo(12)?, tam)?;
        if !nombre.eq_ignore_ascii_case("gameinput.dll") {
            return Some(None);
        }
        let (busca, dirs) = (campo(0)?, campo(16)?);
        for i in 0..64usize {
            let v = safe_read::<u64>(base + busca as usize + i * 8)?;
            if v == 0 {
                break;
            }
            if v == (1 << 63) | 1 {
                let r = base + dirs as usize + i * 8;
                return Some((dirs != 0 && r.is_multiple_of(8) && (r - base) < tam as usize).then_some(r));
            }
        }
        Some(None)
    };
    let inicio = base + tabla as usize;
    // Hacia delante es lo normal; hacia atras, cuando la cabecera apunta a la fila vacia del final.
    for i in 0..512 {
        match ranura(inicio + i * FILA) {
            Some(Some(r)) => return Some(r),
            Some(None) => {}
            None => break,
        }
    }
    for i in 1..512 {
        match ranura(inicio.checked_sub(i * FILA)?) {
            Some(Some(r)) => return Some(r),
            Some(None) => {}
            None => break,
        }
    }
    None
}

fn modulos() -> Vec<usize> {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::ProcessStatus::K32EnumProcessModules;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut v: Vec<*mut c_void> = vec![std::ptr::null_mut(); 2048];
    let mut hace_falta = 0u32;
    // SAFETY: `v` tiene el tamano indicado.
    unsafe {
        let bytes = (v.len() * size_of::<*mut c_void>()) as u32;
        let ok = K32EnumProcessModules(GetCurrentProcess(), v.as_mut_ptr(), bytes, &mut hace_falta) != 0;
        v.truncate(if ok { hace_falta as usize / size_of::<*mut c_void>() } else { 0 });
        v.insert(0, GetModuleHandleW(std::ptr::null()));
    }
    v.into_iter().map(|m| m as usize).filter(|&m| m > 0x1_0000).collect()
}

/// El `GameInput.dll` de Windows puede tener otra version de la interfaz: ese no se toca.
fn es_de_windows(direccion: usize) -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleExW};
    let mut m = std::ptr::null_mut();
    let mut ruta = [0u16; 512];
    // SAFETY: FROM_ADDRESS | UNCHANGED_REFCOUNT, y `ruta` con su longitud.
    let n = unsafe {
        if GetModuleHandleExW(6, direccion as *const u16, &mut m) == 0 {
            return false;
        }
        GetModuleFileNameW(m, ruta.as_mut_ptr(), ruta.len() as u32) as usize
    };
    let ruta = String::from_utf16_lossy(&ruta[..n]).to_ascii_lowercase();
    ruta.rsplit(['\\', '/']).next().is_some_and(|f| f.starts_with("gameinput"))
}

// ---------- Engancharse ----------

fn metodo(objeto: usize, n: usize) -> Option<usize> {
    let tabla = safe_read::<usize>(objeto)?;
    safe_read::<usize>(tabla + n).filter(|&f| f > 0x1_0000)
}

fn cambiar(entrada: usize, orig: &AtomicUsize, nuestra: usize) -> bool {
    use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
    let Some(actual) = safe_read::<usize>(entrada).filter(|&f| f > 0x1_0000) else { return false };
    if actual == nuestra {
        return true;
    }
    orig.store(actual, Ordering::Release);
    let mut antes = 0;
    // SAFETY: una entrada alineada de la tabla de funciones, legible. Se deja la proteccion como estaba.
    unsafe {
        if VirtualProtect(entrada as *const _, 8, PAGE_READWRITE, &mut antes) == 0 {
            return false;
        }
        (*(entrada as *const AtomicUsize)).store(nuestra, Ordering::Release);
        VirtualProtect(entrada as *const _, 8, antes, &mut antes);
    }
    true
}

/// Pide al programa su `GameInput` y sustituye los metodos de lectura.
pub(crate) fn enganchar(ranura: usize) -> bool {
    let Some(crear) = safe_read::<usize>(ranura).filter(|&f| (0x1_0000..0x7FFF_FFFF_0000).contains(&f)) else {
        return false;
    };
    if safe_read::<u8>(crear).is_none() || es_de_windows(crear) {
        return false;
    }
    // SAFETY: `crear` es el `GameInputCreate` que usa el juego; las posiciones son las de su interfaz.
    unsafe {
        let mut entrada = 0usize;
        if std::mem::transmute::<usize, Crear>(crear)(&mut entrada) != 0 || entrada == 0 {
            return false;
        }
        let Some(leer) = metodo(entrada, 0x20) else { return false };
        let mut lectura = 0usize;
        if std::mem::transmute::<usize, LecturaActual>(leer)(entrada, MANDO, 0, &mut lectura) != 0 || lectura == 0 {
            return false;
        }
        let tabla = safe_read::<usize>(lectura);
        let hecho = tabla.is_some_and(|t| {
            cambiar(t + 0xB0, &ORIG_MANDO, leer_mando as *const () as usize)
                && cambiar(t + 0x78, &ORIG_TECLAS, leer_teclas as *const () as usize)
        });
        if let Some(soltar) = metodo(lectura, 0x10) {
            std::mem::transmute::<usize, Soltar>(soltar)(lectura);
        }
        PUESTO.store(hecho, Ordering::Release);
        hecho
    }
}

/// Busca la importacion en segundo plano hasta dar con ella. `avisar` escribe en el registro.
pub fn vigilar(avisar: fn(&str)) {
    static UNA_VEZ: Once = Once::new();
    UNA_VEZ.call_once(|| {
        let _ = std::thread::Builder::new().name("menyoo-gameinput".into()).spawn(move || {
            let mut dibujando = 0u32;
            for _ in 0..1200 {
                std::thread::sleep(Duration::from_millis(500));
                if !crate::enabled() || !crate::config::controller_support_enabled() {
                    continue;
                }
                // Con el juego ya en pantalla: asi es el, y no nosotros, quien arranca su GameInput.
                dibujando = if crate::swapchain_lista() { dibujando + 1 } else { 0 };
                if dibujando < 4 {
                    continue;
                }
                if modulos().into_iter().filter_map(buscar_ranura).any(enganchar) {
                    avisar("[Menyoo DX12] Mando: conectado al GameInput del recompilador (Tequila y compatibles).");
                    return;
                }
            }
        });
    });
}

// ---------- Lo que ve cada uno ----------

static ULTIMA: AtomicU64 = AtomicU64::new(0);
static QUITADO: AtomicU32 = AtomicU32::new(0);
static TODO_QUITADO: AtomicBool = AtomicBool::new(false);
static ANTES: AtomicU32 = AtomicU32::new(0);
static DEL_TECLADO: AtomicU32 = AtomicU32::new(0);
static ACORDE: AtomicBool = AtomicBool::new(false);

/// De `botones`, los que son de un mando de verdad. El recompilador convierte teclas y raton en botones;
/// Menyoo ya lee el teclado por su cuenta, y contarlos dos veces moveria el menu de dos en dos.
fn del_mando(botones: u32, hay_tecla: impl Fn() -> bool) -> u32 {
    let antes = ANTES.swap(botones, Ordering::Relaxed);
    let mut teclado = DEL_TECLADO.load(Ordering::Relaxed) & botones;
    let nuevos = botones & !antes;
    if nuevos != 0 && hay_tecla() {
        teclado |= nuevos;
    }
    DEL_TECLADO.store(teclado, Ordering::Relaxed);
    botones & !teclado
}

fn alguna_tecla() -> bool {
    // 0xC3..=0xDA son las teclas virtuales que Windows da a los propios mandos.
    (1..=0xFE).filter(|vk| !(0xC3..=0xDA).contains(vk)).any(crate::key_down)
}

/// La combinacion que abre el menu no debe sacar ademas el telefono: se quita el boton que la completa.
fn acorde(botones: u32, antes: u32) -> u32 {
    if !crate::config::pad_open_combo_enabled() {
        return 0;
    }
    let (mascara, gatillo) = crate::active_pad_combo_spec();
    let resto = mascara & !gatillo;
    if gatillo == 0 || resto == 0 {
        return 0;
    }
    if botones & gatillo == 0 {
        ACORDE.store(false, Ordering::Relaxed);
    } else if antes & gatillo == 0 && antes & resto == resto && botones & resto == resto {
        ACORDE.store(true, Ordering::Relaxed);
    }
    if ACORDE.load(Ordering::Relaxed) { gatillo } else { 0 }
}

/// Entrega `e` al menu si es una lectura nueva y le quita lo que el juego no debe recibir.
fn repartir(e: &mut Estado, nueva: bool, hay_tecla: impl Fn() -> bool) {
    if nueva {
        let antes = ANTES.load(Ordering::Relaxed);
        let crudo = e.botones & BOTONES;
        let suyo = del_mando(crudo, &hay_tecla);
        // Las teclas de andar mueven tambien la palanca: solo cuenta si no hay ninguna pulsada.
        let palancas = suyo == crudo && !hay_tecla();
        crate::note_gameinput_gamepad(suyo, palancas.then_some((e.lt, e.rt, e.lx, e.ly)));
        let xb = crate::config::bridge_pad_mask_to_xinput(crudo);
        let quitar = crate::xinput_suppressed_buttons_mask_for(3, xb);
        QUITADO.store(crate::xinput_wbuttons_to_bridge_mask(quitar) | acorde(crudo, antes), Ordering::Relaxed);
        TODO_QUITADO.store(crate::blocks_game_controller_analog(), Ordering::Relaxed);
    }
    // El juego repasa tambien lecturas anteriores: se les aplica lo mismo que a la ultima.
    if TODO_QUITADO.load(Ordering::Relaxed) {
        *e = Estado::default();
    } else {
        e.botones &= !QUITADO.load(Ordering::Relaxed);
    }
}

unsafe extern "system" fn leer_mando(lectura: usize, salida: *mut Estado) -> bool {
    let orig = ORIG_MANDO.load(Ordering::Acquire);
    if orig == 0 {
        return false;
    }
    // SAFETY: el metodo original con sus mismos argumentos.
    let hay = unsafe { std::mem::transmute::<usize, LeerMando>(orig)(lectura, salida) };
    if !hay || salida.is_null() || !crate::enabled() || !crate::config::controller_support_enabled() {
        return hay;
    }
    let n = metodo(lectura, 0x20)
        // SAFETY: `GetSequenceNumber` de la misma lectura.
        .map_or(u64::MAX, |f| unsafe { std::mem::transmute::<usize, Secuencia>(f)(lectura, MANDO) });
    let nueva = n >= ULTIMA.fetch_max(n, Ordering::AcqRel);
    // SAFETY: el original acaba de escribir un estado completo en `salida`.
    repartir(unsafe { &mut *salida }, nueva, alguna_tecla);
    true
}

unsafe extern "system" fn leer_teclas(lectura: usize, caben: u32, salida: *mut Tecla) -> u32 {
    let orig = ORIG_TECLAS.load(Ordering::Acquire);
    if orig == 0 {
        return 0;
    }
    // SAFETY: el metodo original con sus mismos argumentos.
    let n = unsafe { std::mem::transmute::<usize, LeerTeclas>(orig)(lectura, caben, salida) };
    if n == 0 || n > caben || salida.is_null() || !crate::enabled() {
        return n;
    }
    // SAFETY: el original ha escrito `n` teclas en `salida`.
    let teclas = unsafe { std::slice::from_raw_parts_mut(salida, n as usize) };
    let mut quedan = 0;
    for i in 0..teclas.len() {
        if !crate::blocks_game_vk(u32::from(teclas[i].vk)) {
            teclas[quedan] = teclas[i];
            quedan += 1;
        }
    }
    // Quien se fie del numero que pidio antes encuentra teclas vacias, no restos.
    teclas[quedan..].fill(Tecla::default());
    quedan as u32
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Una imagen minima con dos librerias importadas. `al_final`: como la deja Tequila clasico.
    fn imagen(al_final: bool) -> Vec<u64> {
        let mut v = vec![0u64; 0x3000 / 8];
        let b = v.as_mut_ptr().cast::<u8>();
        let p32 = |o: usize, x: u32| unsafe { b.add(o).cast::<u32>().write_unaligned(x) };
        let txt = |o: usize, t: &[u8]| unsafe { std::ptr::copy_nonoverlapping(t.as_ptr(), b.add(o), t.len()) };
        p32(0, 0x5A4D);
        p32(0x3C, 0x80);
        p32(0x80, 0x4550);
        p32(0x98, 0x20B);
        p32(0x98 + 56, 0x3000);
        p32(0x98 + 120, if al_final { 0x1000 + 40 } else { 0x1000 });
        txt(0x1100, b"kernel32.dll\0");
        txt(0x1120, b"GameInput.dll\0");
        for (fila, nombre, busca, dirs) in [(0x1000, 0x1100, 0x1200, 0x2000), (0x1014, 0x1120, 0x1240, 0x2040)] {
            p32(fila, busca);
            p32(fila + 12, nombre);
            p32(fila + 16, dirs);
        }
        v[0x1200 / 8] = (1 << 63) | 1;
        v[0x1240 / 8] = (1 << 63) | 1;
        v
    }

    #[test]
    fn encuentra_la_importacion_en_tequila_nativo_y_clasico() {
        for al_final in [false, true] {
            let v = imagen(al_final);
            let base = v.as_ptr() as usize;
            assert_eq!(buscar_ranura(base), Some(base + 0x2040), "al_final={al_final}");
        }
        assert_eq!(buscar_ranura(vec![0u64; 512].as_ptr() as usize), None);
    }

    // Un recompilador de mentira con la misma interfaz que Tequila.
    static PAD: std::sync::Mutex<(u32, u64)> = std::sync::Mutex::new((0, 1));
    static mut TABLA_ENTRADA: [usize; 22] = [0; 22];
    static mut TABLA_LECTURA: [usize; 25] = [0; 25];
    static mut OBJETO: usize = 0;
    static mut LECTURA: usize = 0;
    unsafe extern "system" fn f_crear(o: *mut usize) -> i32 {
        unsafe { *o = &raw const OBJETO as usize };
        0
    }
    unsafe extern "system" fn f_actual(_: usize, k: u32, _: usize, o: *mut usize) -> i32 {
        assert_eq!(k, MANDO);
        unsafe { *o = &raw const LECTURA as usize };
        0
    }
    unsafe extern "system" fn f_soltar(_: usize) -> u32 {
        0
    }
    unsafe extern "system" fn f_secuencia(_: usize, _: u32) -> u64 {
        PAD.lock().unwrap().1
    }
    unsafe extern "system" fn f_mando(_: usize, o: *mut Estado) -> bool {
        unsafe { *o = Estado { botones: PAD.lock().unwrap().0, ly: 0.9, ..Estado::default() } };
        true
    }
    unsafe extern "system" fn f_teclas(_: usize, n: u32, o: *mut Tecla) -> u32 {
        assert!(n >= 2);
        unsafe {
            *o = Tecla { vk: 0x28, ..Tecla::default() };
            *o.add(1) = Tecla { vk: 0x57, ..Tecla::default() };
        }
        2
    }

    #[test]
    fn el_mando_mueve_el_menu_y_no_el_juego() {
        let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        crate::config::set_controller_support_enabled(true);
        let forzado = crate::PREVIEW_FORCED.swap(true, Ordering::SeqCst);
        crate::clear_menu_close_nav_latch();
        crate::clear_pad_capture_close_latch();
        unsafe {
            TABLA_ENTRADA[4] = f_actual as *const () as usize;
            TABLA_LECTURA[2] = f_soltar as *const () as usize;
            TABLA_LECTURA[4] = f_secuencia as *const () as usize;
            TABLA_LECTURA[15] = f_teclas as *const () as usize;
            TABLA_LECTURA[22] = f_mando as *const () as usize;
            OBJETO = &raw const TABLA_ENTRADA as usize;
            LECTURA = &raw const TABLA_LECTURA as usize;
        }
        let ranura = Box::new(f_crear as *const () as usize);
        assert!(enganchar(&raw const *ranura as usize));
        assert!(enganchar(&raw const *ranura as usize), "repetirlo no se engancha a si mismo");
        // Lee como lo hace el juego, por la tabla.
        let juego = |botones: u32, sec: u64| {
            *PAD.lock().unwrap() = (botones, sec);
            let mut e = Estado::default();
            let f: LeerMando = unsafe { std::mem::transmute((&raw const TABLA_LECTURA[22]).read_volatile()) };
            assert!(unsafe { f(&raw const LECTURA as usize, &mut e) });
            e
        };
        const ABAJO: u32 = 0x80;
        const X: u32 = 0x10;

        // Cerrado: todo llega al juego, y el menu lo ve.
        let abierto = crate::BRIDGE.menu_open.swap(false, Ordering::SeqCst);
        crate::config::set_block_all_game_input_while_open(false);
        let _ = juego(0, 1);
        let e = juego(ABAJO | X, 2);
        assert_eq!((e.botones, e.ly), (ABAJO | X, 0.9));
        assert_eq!(crate::gameinput_mask(), Some(ABAJO | X));
        let _ = juego(0, 3);

        // Abierto: la cruceta es del menu; el resto sigue siendo del juego.
        crate::BRIDGE.menu_open.store(true, Ordering::SeqCst);
        let e = juego(ABAJO | X, 4);
        assert_eq!(e.botones, X);
        assert_eq!(crate::gameinput_mask(), Some(ABAJO | X));
        // Una lectura vieja que el juego repasa no vuelve a llegar al menu.
        let _ = juego(0, 5);
        let e = juego(ABAJO, 4);
        assert_eq!((e.botones, crate::gameinput_mask()), (0, Some(0)));

        // Con "bloquear todo" el juego no recibe ni las palancas.
        crate::config::set_block_all_game_input_while_open(true);
        crate::config::set_controller_passthrough_while_open(false);
        assert_eq!(juego(X, 6), Estado::default());
        assert_eq!(crate::gameinput_mask(), Some(X));

        // Teclas: la flecha es del menu.
        crate::config::set_block_all_game_input_while_open(false);
        let mut t = [Tecla::default(); 4];
        let f: LeerTeclas = unsafe { std::mem::transmute((&raw const TABLA_LECTURA[15]).read_volatile()) };
        assert_eq!(unsafe { f(&raw const LECTURA as usize, 4, t.as_mut_ptr()) }, 1);
        assert_eq!((t[0].vk, t[1].vk), (0x57, 0));

        crate::config::set_block_all_game_input_while_open(true);
        crate::BRIDGE.menu_open.store(abierto, Ordering::SeqCst);
        crate::note_gameinput_gamepad(0, None);
        crate::PREVIEW_FORCED.store(forzado, Ordering::SeqCst);
    }

    /// De punta a punta: lo que lee el juego baja el cursor del menu, un paso por pulsacion.
    #[test]
    fn cada_pulsacion_baja_una_linea() {
        let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let forzado = crate::PREVIEW_FORCED.swap(true, Ordering::SeqCst);
        crate::config::set_controller_support_enabled(true);
        crate::clear_menu_close_nav_latch();
        crate::clear_pad_capture_close_latch();
        let pulsar = |m: u32| {
            crate::note_gameinput_gamepad(m, None);
            crate::poll_xinput_analog(true);
        };
        // El runtime se crea antes de fijar la combinacion: al crearse lee la configuracion.
        crate::with_state_mut(|s| s.close_menu());
        crate::config::set_controller_support_enabled(true);
        crate::config::set_pad_open_combo_config_ordered(true, crate::config::PAD_OPEN_COMBO_DEFAULT, 0);
        const RB: u32 = 0x800;
        const ABAJO: u32 = 0x80;
        // Se abre con RB + cruceta abajo, sin que esa pulsacion mueva ya el cursor.
        for m in [0, RB, RB | ABAJO, 0] {
            pulsar(m);
        }
        assert!(crate::is_open());
        crate::with_state_mut(|s| {
            s.current_sub = crate::menu::SubmenuId::MainMenu;
            s.current_op = 2;
        });
        for paso in 1..=3 {
            pulsar(ABAJO);
            pulsar(ABAJO);
            pulsar(0);
            assert_eq!(crate::with_state_mut(|s| s.current_op), 2 + paso);
            // Menyoo descarta repeticiones en menos de 24 ms.
            std::thread::sleep(Duration::from_millis(30));
        }
        pulsar(RB);
        pulsar(RB | ABAJO);
        assert!(!crate::is_open());
        pulsar(0);
        crate::PREVIEW_FORCED.store(forzado, Ordering::SeqCst);
    }

    #[test]
    fn las_teclas_convertidas_en_botones_no_cuentan() {
        let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        ANTES.store(0, Ordering::SeqCst);
        DEL_TECLADO.store(0, Ordering::SeqCst);
        // La flecha abajo del teclado llega como cruceta: no es del mando hasta que se suelta.
        assert_eq!(del_mando(0x80, || true), 0);
        assert_eq!(del_mando(0x80, || false), 0);
        assert_eq!(del_mando(0x84, || false), 0x04);
        assert_eq!(del_mando(0, || false), 0);
        assert_eq!(del_mando(0x80, || false), 0x80);
        let _ = del_mando(0, || false);
    }
}
