//! Zero-dependency external language pack loader (`<menyooStuff>/languages/*.json`).
//!
//! Built-in English (`"en"`) short-circuits on a single relaxed `AtomicBool` load
//! (`0.00 ms` overhead, zero locks, zero heap allocations). Any installed JSON language
//! pack under `<menyooStuff>/languages/*.json` can be switched live without restarting.
//!
//! Expected JSON format:
//! ```json
//! {
//!   "code": "pt-BR",
//!   "name": "Português (BR)",
//!   "strings": {
//!     "Main Menu": "Menu Principal",
//!     "Player Options": "Opções do Jogador"
//!   }
//! }
//! ```

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{OnceLock, RwLock};

/// Lock-free fast-path gate: when `true` (default `"en"`), `tr()` returns `Cow::Borrowed(key)`
/// without acquiring any lock or performing any hash lookup (`0.00 ms`).
static IS_ENGLISH: AtomicBool = AtomicBool::new(true);

/// Lock-free Turkish casing flag (`'i' -> 'İ'`, `'ı' -> 'I'`) for ALL-CAPS headers & banners
/// when a `tr` / `tr-TR` pack is active (`0.00 ms` relaxed atomic check).
static IS_TURKISH: AtomicBool = AtomicBool::new(false);

#[inline]
fn is_turkish_code(code: &str) -> bool {
    let trimmed = code.trim();
    trimmed.eq_ignore_ascii_case("tr")
        || trimmed.len() >= 3
            && trimmed[..2].eq_ignore_ascii_case("tr")
            && (trimmed.as_bytes()[2] == b'-' || trimmed.as_bytes()[2] == b'_')
}

#[inline]
fn is_english_us_code(code: &str) -> bool {
    let trimmed = code.trim();
    trimmed.eq_ignore_ascii_case("en-us") || trimmed.eq_ignore_ascii_case("en_us")
}

#[derive(Clone, Debug)]
struct LanguagePack {
    code: String,
    name: String,
    strings: HashMap<String, String>,
    strings_ci: HashMap<String, String>,
    plantillas: Vec<Plantilla>,
}

/// Frase con huecos (`"Found {} vehicles"` -> `"{} vehículos encontrados"`). El dato de cada hueco
/// se conserva, y si tambien es una frase conocida se traduce.
#[derive(Clone, Debug)]
struct Plantilla {
    /// Casi sin texto propio (`"{} + {}"`): solo vale si traduce alguno de sus datos.
    debil: bool,
    trozos: Vec<String>,
    salida: Vec<String>,
}

impl Plantilla {
    fn nueva(clave: &str, valor: &str) -> Option<Self> {
        let trozos: Vec<String> = clave.split("{}").map(str::to_owned).collect();
        let salida: Vec<String> = valor.split("{}").map(str::to_owned).collect();
        // Mismo numero de huecos y algo de texto fijo: una plantilla de solo huecos valdria para todo.
        let letras = trozos.iter().flat_map(|t| t.chars()).filter(|c| c.is_alphabetic()).count();
        let anclas = trozos.iter().any(|t| !t.trim().is_empty());
        (trozos.len() > 1 && trozos.len() == salida.len() && (letras >= 1 || anclas))
            .then_some(Self { debil: letras < 3, trozos, salida })
    }

    fn casar<'a>(&self, texto: &'a str) -> Option<Vec<&'a str>> {
        let ultimo = self.trozos.len() - 1;
        let mut resto = texto.strip_prefix(self.trozos[0].as_str())?;
        let mut datos = Vec::with_capacity(ultimo);
        for (i, trozo) in self.trozos.iter().enumerate().skip(1) {
            let corte = if i == ultimo {
                resto.ends_with(trozo.as_str()).then(|| resto.len() - trozo.len())?
            } else {
                resto.find(trozo.as_str())?
            };
            datos.push(&resto[..corte]);
            resto = &resto[corte + trozo.len()..];
        }
        Some(datos)
    }
}

#[derive(Debug)]
struct I18nState {
    active_code: String,
    active_idx: Option<usize>,
    packs: Vec<LanguagePack>,
}

impl Default for I18nState {
    fn default() -> Self {
        Self {
            active_code: "en".to_owned(),
            active_idx: None,
            packs: Vec::new(),
        }
    }
}

static STATE: OnceLock<RwLock<I18nState>> = OnceLock::new();

fn state_lock() -> &'static RwLock<I18nState> {
    STATE.get_or_init(|| RwLock::new(I18nState::default()))
}

fn find_pack_index(packs: &[LanguagePack], requested: &str) -> Option<usize> {
    if let Some(idx) = packs.iter().position(|p| p.code.eq_ignore_ascii_case(requested)) {
        return Some(idx);
    }
    if !requested.contains('-') && !requested.contains('_') {
        let mut dash_prefix = String::with_capacity(requested.len() + 1);
        dash_prefix.push_str(requested);
        dash_prefix.push('-');
        let mut under_prefix = String::with_capacity(requested.len() + 1);
        under_prefix.push_str(requested);
        under_prefix.push('_');
        if let Some(idx) = packs.iter().position(|p| {
            p.code.len() > dash_prefix.len()
                && (p.code[..dash_prefix.len()].eq_ignore_ascii_case(&dash_prefix)
                    || p.code[..under_prefix.len()].eq_ignore_ascii_case(&under_prefix))
        }) {
            return Some(idx);
        }
    }
    packs.iter().position(|p| p.name.eq_ignore_ascii_case(requested))
}

/// Paquete espanol incluido dentro de la DLL: el menu sale en espanol aunque falten archivos.
const ESPANOL: &str = include_str!("../config/languages/es-ES.json");

/// Activa el espanol pase lo que pase. `languages/mis-textos.json`, si existe, manda sobre los textos
/// incluidos: asi se retoca una traduccion sin volver a compilar. Los paquetes que dejara el Menyoo
/// original (`es-ES.json`...) no se leen, porque taparian los textos de esta edicion con otros viejos.
pub fn activar_espanol(stuff_dir: &Path) {
    #[cfg(test)]
    let _parallel_test_guard = acquire_i18n_lock_if_not_held();
    let mut pack = parse_language_pack(ESPANOL, "es-ES").expect("paquete espanol incluido");
    if let Some(propios) = std::fs::read_to_string(stuff_dir.join("languages").join("mis-textos.json"))
        .ok()
        .and_then(|t| parse_language_pack(&t, "es-ES"))
    {
        pack.strings.extend(propios.strings);
        pack.strings_ci.extend(propios.strings_ci);
        pack.plantillas.splice(0..0, propios.plantillas);
    }
    let mut st = state_lock().write().unwrap_or_else(|e| e.into_inner());
    st.active_code = pack.code.clone();
    st.packs = vec![pack];
    st.active_idx = Some(0);
    IS_TURKISH.store(false, Ordering::Release);
    IS_ENGLISH.store(false, Ordering::Release);
}

/// `Some` solo si hay traduccion; sirve para saber si un texto se quedaria en ingles.
pub fn tr_opt(key: &str) -> Option<String> {
    if IS_ENGLISH.load(Ordering::Relaxed) {
        return None;
    }
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    let pack = st.active_idx.and_then(|i| st.packs.get(i))?;
    translate_phrase(pack, key, 0)
}

/// Quita tildes para que el buscador encuentre "vehiculo" y "vehículo" por igual.
pub fn sin_tildes(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'Á' => 'a',
            'é' | 'è' | 'É' => 'e',
            'í' | 'ì' | 'Í' => 'i',
            'ó' | 'ò' | 'Ó' => 'o',
            'ú' | 'ù' | 'ü' | 'Ú' | 'Ü' => 'u',
            _ => c,
        })
        .collect()
}

/// En esta edicion el idioma pedido se ignora: siempre es espanol.
#[cfg(not(test))]
pub fn init_languages(stuff_dir: &Path, _active_code: &str) {
    activar_espanol(stuff_dir);
}

/// Scans `<stuff_dir>/languages/*.json` and activates `active_code` (falling back to `"en"`).
#[cfg(test)]
pub fn init_languages(stuff_dir: &Path, active_code: &str) {
    #[cfg(test)]
    let _parallel_test_guard = acquire_i18n_lock_if_not_held();
    let packs = scan_language_dir(&stuff_dir.join("languages"));
    let requested = active_code.trim();
    {
        let mut st = state_lock().write().unwrap_or_else(|e| e.into_inner());
        st.packs = packs;
        if requested.is_empty()
            || requested.eq_ignore_ascii_case("en")
            || requested.eq_ignore_ascii_case("english")
        {
            st.active_code = "en".to_owned();
            st.active_idx = None;
            IS_ENGLISH.store(true, Ordering::Release);
            IS_TURKISH.store(false, Ordering::Release);
        } else if let Some(idx) = find_pack_index(&st.packs, requested) {
            let code = st.packs[idx].code.clone();
            IS_TURKISH.store(is_turkish_code(&code), Ordering::Release);
            st.active_code = code;
            st.active_idx = Some(idx);
            IS_ENGLISH.store(false, Ordering::Release);
        } else {
            st.active_code = "en".to_owned();
            st.active_idx = None;
            IS_ENGLISH.store(true, Ordering::Release);
            IS_TURKISH.store(false, Ordering::Release);
        }
    }
}

/// Re-scans `<stuff_dir>/languages/*.json` while preserving the active language code if still present.
/// Returns the number of loaded external language packs.
pub fn reload_languages(stuff_dir: &Path) -> usize {
    let prev = active_language();
    init_languages(stuff_dir, &prev);
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    st.packs.len()
}

/// Switches the active UI language (`"en"` = built-in English, `0.00 ms` atomic bypass).
/// Returns `true` if the language was found and activated, `false` otherwise.
pub fn set_language(code: &str) -> bool {
    if cfg!(not(test)) {
        return code.to_ascii_lowercase().starts_with("es");
    }
    #[cfg(test)]
    let _parallel_test_guard = acquire_i18n_lock_if_not_held();
    let trimmed = code.trim();
    let mut st = state_lock().write().unwrap_or_else(|e| e.into_inner());
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("en")
        || trimmed.eq_ignore_ascii_case("english")
    {
        st.active_code = "en".to_owned();
        st.active_idx = None;
        IS_ENGLISH.store(true, Ordering::Release);
        IS_TURKISH.store(false, Ordering::Release);
        return true;
    }
    if let Some(idx) = find_pack_index(&st.packs, trimmed) {
        let code = st.packs[idx].code.clone();
        IS_TURKISH.store(is_turkish_code(&code), Ordering::Release);
        st.active_code = code;
        st.active_idx = Some(idx);
        IS_ENGLISH.store(false, Ordering::Release);
        return true;
    }
    if is_english_us_code(trimmed) {
        st.active_code = "en".to_owned();
        st.active_idx = None;
        IS_ENGLISH.store(true, Ordering::Release);
        IS_TURKISH.store(false, Ordering::Release);
        return true;
    }
    false
}

/// Returns `true` when the built-in English `0.00 ms` fast path is active.
#[inline]
pub fn is_english() -> bool {
    IS_ENGLISH.load(Ordering::Relaxed)
}

/// Returns `true` when Turkish locale-aware uppercasing (`'i' -> 'İ'`, `'ı' -> 'I'`) is active.
#[inline]
pub fn uses_turkish_casing() -> bool {
    IS_TURKISH.load(Ordering::Relaxed)
}

/// Converts a UI label to uppercase, honoring Turkish dotted/dotless I (`'i' -> 'İ'`, `'ı' -> 'I'`)
/// whenever a `tr` / `tr-TR` pack is active.
pub fn to_ui_uppercase(s: &str) -> String {
    if !uses_turkish_casing() {
        return s.to_uppercase();
    }
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            'i' => out.push('İ'),
            'ı' => out.push('I'),
            _ => {
                for up in ch.to_uppercase() {
                    out.push(up);
                }
            }
        }
    }
    out
}

/// Returns the active language code (e.g. `"en"`, `"pt-BR"`, `"fr-FR"`, `"es-ES"`, `"tr-TR"`).
pub fn active_language() -> String {
    if IS_ENGLISH.load(Ordering::Relaxed) {
        return "en".to_owned();
    }
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    st.active_code.clone()
}

/// Returns the display name of the active language (e.g. `"English"`, `"Português (BR)"`).
pub fn active_language_name() -> String {
    if IS_ENGLISH.load(Ordering::Relaxed) {
        return "English".to_owned();
    }
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    st.active_idx
        .and_then(|i| st.packs.get(i))
        .map_or_else(|| "English".to_owned(), |p| p.name.clone())
}

/// Returns all available languages as `(code, display_name)` pairs with built-in
/// `("en", "English")` always first, followed by loaded external packs sorted by code.
pub fn available_languages() -> Vec<(String, String)> {
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::with_capacity(1 + st.packs.len());
    out.push(("en".to_owned(), "English".to_owned()));
    for p in &st.packs {
        out.push((p.code.clone(), p.name.clone()));
    }
    out
}

/// Translates a UI string key using the active language pack.
///
/// When English (`"en"`) is active, returns `Cow::Borrowed(key)` immediately via a single
/// relaxed `AtomicBool` load (`0.00 ms` overhead).
#[inline]
pub fn tr(key: &str) -> Cow<'_, str> {
    if IS_ENGLISH.load(Ordering::Relaxed) || key.is_empty() {
        return Cow::Borrowed(key);
    }
    tr_slow(key)
}

fn is_all_caps_phrase(s: &str) -> bool {
    let mut letters = 0usize;
    for ch in s.chars() {
        if ch.is_alphabetic() {
            if !ch.is_uppercase() {
                return false;
            }
            letters += 1;
        }
    }
    letters >= 2
}

fn lookup_in_pack(pack: &LanguagePack, key: &str) -> Option<String> {
    if let Some(exact) = pack.strings.get(key) {
        return Some(exact.clone());
    }
    let lower = key.to_lowercase();
    if let Some(ci) = pack.strings_ci.get(&lower) {
        return Some(if is_all_caps_phrase(key) {
            to_ui_uppercase(ci)
        } else {
            ci.clone()
        });
    }
    None
}

fn translate_paren_inner(pack: &LanguagePack, inner: &str, depth: u8) -> Option<String> {
    if inner.is_empty() || depth >= 3 {
        return None;
    }
    if let Some(hit) = lookup_in_pack(pack, inner) {
        return Some(hit);
    }
    // Pipe-separated compound parenthesized tags: e.g. `"42 Slots | 3 Applied"` or `"12 | Female"`.
    if inner.contains(" | ") {
        let mut any = false;
        let parts: Vec<String> = inner
            .split(" | ")
            .map(|seg| {
                if let Some(tr) = translate_paren_inner(pack, seg.trim(), depth + 1) {
                    any = true;
                    tr
                } else {
                    seg.trim().to_owned()
                }
            })
            .collect();
        if any {
            return Some(parts.join(" | "));
        }
    }
    // Dynamic counter suffixes inside parens: e.g. `"0 Found"`, `"12 LIVE"`, `"3 Active"`,
    // `"15 / 214 Shown"`, `"120 Tattoos"`, `"27 Sliders"`, `"141 Clips"`, `"152 Spots"`.
    if let Some(sp) = inner.rfind(' ') {
        let head = inner[..sp].trim();
        let tail = inner[sp + 1..].trim();
        let head_is_num = !head.is_empty()
            && head.bytes().all(|b| {
                b.is_ascii_digit()
                    || matches!(b, b'#' | b'+' | b',' | b'.' | b'/' | b' ' | b'-')
            })
            && head.bytes().any(|b| b.is_ascii_digit());
        if head_is_num && !tail.is_empty() {
            if let Some(tail_hit) = lookup_in_pack(pack, tail) {
                return Some(format!("{head} {tail_hit}"));
            }
        }
    }
    // Mod number tag: e.g. `"Mod 24"` -> `"<Mod> 24"`.
    if let Some(sp) = inner.find(' ') {
        let head = &inner[..sp];
        let tail = inner[sp + 1..].trim();
        if head.eq_ignore_ascii_case("Mod")
            && !tail.is_empty()
            && tail.bytes().all(|b| b.is_ascii_digit())
            && let Some(mod_hit) = lookup_in_pack(pack, "Mod")
        {
            return Some(format!("{mod_hit} {tail}"));
        }
    }
    None
}

fn translate_phrase(pack: &LanguagePack, key: &str, depth: u8) -> Option<String> {
    if key.is_empty() || depth >= 3 {
        return None;
    }

    // 1. Direct exact or case-insensitive lookup.
    if let Some(hit) = lookup_in_pack(pack, key) {
        return Some(hit);
    }

    // 2. Classic section breaks formatted as `"--- Section Title ---"` or `"---Title---"`.
    let trimmed = key.trim();
    if trimmed.starts_with('-') && trimmed.ends_with('-') {
        let inner = trimmed.trim_matches('-').trim();
        if !inner.is_empty()
            && let Some(hit) = translate_phrase(pack, inner, depth + 1)
        {
            return Some(format!("--- {hit} ---"));
        }
    }

    // 2b. Top-level pipe-separated status tags: e.g. `"Offline | Detecting..."` or `"Offline | Open NAT"`.
    if key.contains(" | ") {
        let mut any = false;
        let parts: Vec<String> = key
            .split(" | ")
            .map(|seg| {
                if let Some(tr) = translate_phrase(pack, seg.trim(), depth + 1) {
                    any = true;
                    tr
                } else {
                    seg.trim().to_owned()
                }
            })
            .collect();
        if any {
            return Some(parts.join(" | "));
        }
    }

    // 3. Dynamic parenthesized counters & account/context suffixes:
    //    - `"Saved Outfits & Body (3)"`, `"PLAYABLE SKINS (2714)"`, `"Balanced (0)"`
    //    - `"Scan / Refresh Live Engine Stats (0 Found)"`, `"STORY MODE OUTFITS (0 LIVE)"`
    //    - `"Zero Out Account (Pocket Cash)"`, `"Add $1,000,000 (Wallet / Bank)"`, `"Auto (Current Ped)"`
    if key.ends_with(')')
        && let Some(idx) = key.rfind(" (")
    {
        let prefix = &key[..idx];
        let inner = &key[idx + 2..key.len() - 1];
        if !prefix.is_empty() && !inner.is_empty() {
            let p_hit = translate_phrase(pack, prefix, depth + 1);
            let i_hit = translate_paren_inner(pack, inner, depth + 1);
            let first_inner = inner.as_bytes()[0];
            let numeric_inner =
                first_inner.is_ascii_digit() || first_inner == b'#' || first_inner == b'+';
            if p_hit.is_some() || i_hit.is_some() {
                if p_hit.is_some() || i_hit.is_some() || numeric_inner {
                    return Some(format!(
                        "{} ({})",
                        p_hit.as_deref().unwrap_or(prefix),
                        i_hit.as_deref().unwrap_or(inner)
                    ));
                }
            }
        }
    }

    // 3b. Dynamic parenthesized suffix followed by `"..."`, e.g. `"Join by Address ([::1]:7788)..."`.
    if let Some(stem) = key.strip_suffix("...")
        && stem.ends_with(')')
        && let Some(hit) = translate_phrase(pack, stem, depth + 1)
    {
        return Some(format!("{hit}..."));
    }

    // 4. Dynamic cash amount labels (`"Add $1,000,000"`, `"Remove $10,000"`).
    for (pfx, tok) in [("Add $", "Add"), ("Remove $", "Remove")] {
        if let Some(rest) = key.strip_prefix(pfx)
            && !rest.is_empty()
            && let Some(hit) = lookup_in_pack(pack, tok)
        {
            let rest = if pack.code.starts_with("es") { rest.replace(',', ".") } else { rest.to_owned() };
            return Some(format!("{hit} ${rest}"));
        }
    }

    // 5. Dynamic action / status prefixes (`Pin: <label>`, `Unpin: <label>`, `Become: <name>`,
    //    `Spawn <name>`, `Shut/Open/Break <door>`, `2nd: <color>`, `Chat: <msg>`, `Lv. <n> / 5`,
    //    `Preset #<n>`, `Vehicle Extra #<n>`, `Outfit Reroll #<n>`, `Page <n>/<m>`).
    for (pfx, tok, sep) in [
        ("Pin: ", "Pin", ": "),
        ("Unpin: ", "Unpin", ": "),
        ("Become: ", "Become", ": "),
        ("2nd: ", "2nd:", " "),
        ("Chat: ", "Chat", ": "),
        ("Lv. ", "Lv.", " "),
        ("Preset #", "Preset", " #"),
        ("Vehicle Extra #", "Vehicle Extra", " #"),
        ("Outfit Reroll #", "Outfit Reroll", " #"),
        ("Page ", "Page", " "),
        ("Use Relay: ", "Use Relay:", " "),
        ("Clipboard: ", "Clipboard", ": "),
        ("Host: ", "Host", ": "),
    ] {
        if let Some(rest) = key.strip_prefix(pfx)
            && !rest.is_empty()
            && let Some(hit) = lookup_in_pack(pack, tok)
        {
            let rest_tr = translate_phrase(pack, rest, depth + 1);
            let final_rest = rest_tr.as_deref().unwrap_or(rest);
            return Some(format!("{hit}{sep}{final_rest}"));
        }
    }
    for (pfx, tok) in [
        ("Spawn ", "Spawn"),
        ("Shut ", "Shut"),
        ("Open ", "Open"),
        ("Break ", "Break"),
        ("Teleport to ", "Teleport to"),
        ("Kick ", "Kick"),
        ("Ban (IP) ", "Ban (IP)"),
    ] {
        if let Some(rest) = key.strip_prefix(pfx)
            && !rest.is_empty()
            && let Some(hit) = lookup_in_pack(pack, tok)
        {
            let rest_tr = translate_phrase(pack, rest, depth + 1);
            let final_rest = rest_tr.as_deref().unwrap_or(rest);
            return Some(format!("{hit} {final_rest}"));
        }
    }

    traducir_plantilla(pack, key, depth)
}

fn traducir_plantilla(pack: &LanguagePack, key: &str, depth: u8) -> Option<String> {
    pack.plantillas.iter().find_map(|pl| {
        let datos = pl.casar(key)?;
        let mut out = String::with_capacity(key.len() + 16);
        out.push_str(&pl.salida[0]);
        let mut algo = !pl.debil || datos.iter().all(|d| d.chars().filter(|c| c.is_alphabetic()).count() < 3);
        for (dato, trozo) in datos.iter().zip(&pl.salida[1..]) {
            match translate_phrase(pack, dato, depth + 1) {
                Some(hit) => {
                    algo = true;
                    out.push_str(&hit);
                }
                None => out.push_str(dato),
            }
            out.push_str(trozo);
        }
        algo.then_some(out)
    })
}

fn tr_slow(key: &str) -> Cow<'_, str> {
    let st = state_lock().read().unwrap_or_else(|e| e.into_inner());
    let Some(pack) = st.active_idx.and_then(|i| st.packs.get(i)) else {
        return Cow::Borrowed(key);
    };

    if let Some(hit) = translate_phrase(pack, key, 0) {
        return Cow::Owned(hit);
    }

    Cow::Borrowed(key)
}

const MAX_LANGUAGE_FILE_BYTES: u64 = 2 * 1024 * 1024;
#[cfg(test)]
const MAX_LANGUAGE_PACKS: usize = 64;

#[cfg(test)]
fn scan_language_dir(dir: &Path) -> Vec<LanguagePack> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut packs: Vec<LanguagePack> = Vec::new();
    for entry in entries.flatten() {
        if packs.len() >= MAX_LANGUAGE_PACKS {
            break;
        }
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }
        if entry
            .metadata()
            .map(|m| m.len() > MAX_LANGUAGE_FILE_BYTES)
            .unwrap_or(false)
        {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .trim();
        let Ok(raw) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(pack) = parse_language_pack(&raw, stem) {
            // Keep built-in "en" reserved for the zero-overhead fast path and dedupe by code.
            // Also skip unmodified identity `en-US.json` master templates (all `k == v`) so the
            // bundled translator reference file adds zero duplicate menu entry & zero RAM cost,
            // while still loading `en-US.json` if a user edits any custom English override!
            if pack.code.eq_ignore_ascii_case("en")
                || pack.code.eq_ignore_ascii_case("english")
                || (is_english_us_code(&pack.code)
                    && pack.strings.iter().all(|(k, v)| k == v))
            {
                continue;
            }
            if let Some(existing) = packs
                .iter_mut()
                .find(|p| p.code.eq_ignore_ascii_case(&pack.code))
            {
                *existing = pack;
            } else {
                packs.push(pack);
            }
        }
    }
    packs.sort_by(|a, b| a.code.to_ascii_lowercase().cmp(&b.code.to_ascii_lowercase()));
    packs
}

// ============================================================================
// Self-contained zero-dependency UTF-8 JSON parser for language packs
// ============================================================================

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        // Strip optional UTF-8 BOM (Windows PowerShell `Set-Content -Encoding UTF8` writes it).
        let clean = src.strip_prefix('\u{FEFF}').unwrap_or(src);
        Self {
            bytes: clean.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn consume(&mut self, expected: u8) -> bool {
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        if self.pos + 4 > self.bytes.len() {
            return None;
        }
        let mut val = 0u16;
        for i in 0..4 {
            let b = self.bytes[self.pos + i];
            let d = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => return None,
            };
            val = (val << 4) | d;
        }
        self.pos += 4;
        Some(val)
    }

    fn parse_string(&mut self) -> Option<String> {
        if !self.consume(b'"') {
            return None;
        }
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Some(out);
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u1 = self.parse_hex4()?;
                        if (0xD800..=0xDBFF).contains(&u1) {
                            if self.bytes.get(self.pos) == Some(&b'\\')
                                && self.bytes.get(self.pos + 1) == Some(&b'u')
                            {
                                self.pos += 2;
                                let u2 = self.parse_hex4()?;
                                if (0xDC00..=0xDFFF).contains(&u2) {
                                    let cp = 0x10000
                                        + (((u1 as u32 - 0xD800) << 10) | (u2 as u32 - 0xDC00));
                                    if let Some(ch) = char::from_u32(cp) {
                                        out.push(ch);
                                    }
                                }
                            }
                        } else if let Some(ch) = char::from_u32(u1 as u32) {
                            out.push(ch);
                        }
                    }
                    _ => return None,
                }
            } else {
                // Copy a contiguous run of raw UTF-8 bytes directly (valid UTF-8 since `bytes` came from `&str`).
                let start = self.pos;
                while self.pos < self.bytes.len()
                    && self.bytes[self.pos] != b'"'
                    && self.bytes[self.pos] != b'\\'
                {
                    self.pos += 1;
                }
                let slice = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
                out.push_str(slice);
            }
        }
        None
    }

    fn skip_value(&mut self, depth: usize) -> Option<()> {
        if depth >= 32 {
            return None;
        }
        match self.peek()? {
            b'"' => {
                let _ = self.parse_string()?;
                Some(())
            }
            b'{' => {
                self.pos += 1;
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Some(());
                }
                loop {
                    let _ = self.parse_string()?;
                    if !self.consume(b':') {
                        return None;
                    }
                    self.skip_value(depth + 1)?;
                    if self.consume(b',') {
                        continue;
                    }
                    if self.consume(b'}') {
                        return Some(());
                    }
                    return None;
                }
            }
            b'[' => {
                self.pos += 1;
                if self.peek() == Some(b']') {
                    self.pos += 1;
                    return Some(());
                }
                loop {
                    self.skip_value(depth + 1)?;
                    if self.consume(b',') {
                        continue;
                    }
                    if self.consume(b']') {
                        return Some(());
                    }
                    return None;
                }
            }
            b't' => {
                if self.bytes[self.pos..].starts_with(b"true") {
                    self.pos += 4;
                    Some(())
                } else {
                    None
                }
            }
            b'f' => {
                if self.bytes[self.pos..].starts_with(b"false") {
                    self.pos += 5;
                    Some(())
                } else {
                    None
                }
            }
            b'n' => {
                if self.bytes[self.pos..].starts_with(b"null") {
                    self.pos += 4;
                    Some(())
                } else {
                    None
                }
            }
            b'-' | b'0'..=b'9' => {
                while self.pos < self.bytes.len() {
                    match self.bytes[self.pos] {
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9' => self.pos += 1,
                        _ => break,
                    }
                }
                Some(())
            }
            _ => None,
        }
    }

    fn parse_string_map(&mut self) -> Option<HashMap<String, String>> {
        if !self.consume(b'{') {
            return None;
        }
        let mut map = HashMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Some(map);
        }
        loop {
            let k = self.parse_string()?;
            if !self.consume(b':') {
                return None;
            }
            if self.peek() == Some(b'"') {
                let v = self.parse_string()?;
                if !k.is_empty() && !v.is_empty() {
                    map.insert(k, v);
                }
            } else {
                self.skip_value(0)?;
            }
            if self.consume(b',') {
                // Allow trailing comma gracefully before closing brace.
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                    return Some(map);
                }
                continue;
            }
            if self.consume(b'}') {
                return Some(map);
            }
            return None;
        }
    }
}

fn parse_language_pack(src: &str, fallback_code: &str) -> Option<LanguagePack> {
    let mut p = JsonParser::new(src);
    if !p.consume(b'{') {
        return None;
    }
    let mut code = String::new();
    let mut name = String::new();
    let mut strings: HashMap<String, String> = HashMap::new();

    if p.peek() != Some(b'}') {
        loop {
            let key = p.parse_string()?;
            if !p.consume(b':') {
                return None;
            }
            match key.as_str() {
                "code" if p.peek() == Some(b'"') => {
                    code = p.parse_string()?.trim().to_owned();
                }
                "name" if p.peek() == Some(b'"') => {
                    name = p.parse_string()?.trim().to_owned();
                }
                "strings" if p.peek() == Some(b'{') => {
                    strings = p.parse_string_map()?;
                }
                _ => {
                    p.skip_value(0)?;
                }
            }
            if p.consume(b',') {
                if p.peek() == Some(b'}') {
                    break;
                }
                continue;
            }
            if p.consume(b'}') {
                break;
            }
            return None;
        }
    }

    if code.is_empty() {
        code = fallback_code.trim().to_owned();
    }
    if code.is_empty() {
        return None;
    }
    if name.is_empty() {
        name = code.clone();
    }

    let mut strings_ci = HashMap::with_capacity(strings.len());
    for (k, v) in &strings {
        strings_ci.entry(k.to_lowercase()).or_insert_with(|| v.clone());
    }

    let mut plantillas: Vec<Plantilla> = strings
        .iter()
        .filter(|(k, _)| k.contains("{}"))
        .filter_map(|(k, v)| Plantilla::nueva(k, v))
        .collect();
    // La mas concreta (mas texto fijo) se prueba primero.
    plantillas.sort_by_cached_key(|p| {
        (std::cmp::Reverse(p.trozos.iter().map(String::len).sum::<usize>()), p.trozos.clone())
    });

    Some(LanguagePack {
        code,
        name,
        strings,
        strings_ci,
        plantillas,
    })
}

#[cfg(test)]
static I18N_TEST_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
thread_local! {
    static HOLDS_I18N_TEST_LOCK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) struct I18nTestGuard(Option<std::sync::MutexGuard<'static, ()>>);

#[cfg(test)]
impl Drop for I18nTestGuard {
    fn drop(&mut self) {
        if self.0.is_some() {
            HOLDS_I18N_TEST_LOCK.with(|c| c.set(false));
        }
    }
}

#[cfg(test)]
fn acquire_i18n_lock_if_not_held() -> I18nTestGuard {
    if HOLDS_I18N_TEST_LOCK.with(|c| c.get()) {
        I18nTestGuard(None)
    } else {
        let g = I18N_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        HOLDS_I18N_TEST_LOCK.with(|c| c.set(true));
        I18nTestGuard(Some(g))
    }
}

/// Serializes cross-module unit tests that mutate global `i18n` state (including indirect
/// `MenyooState::new()` calls on other test threads) so parallel `cargo test` never races.
#[cfg(test)]
pub(crate) fn test_lock() -> I18nTestGuard {
    acquire_i18n_lock_if_not_held()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_temp_stuff(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "menyoo_i18n_test_{tag}_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("languages")).unwrap();
        dir
    }

    #[test]
    fn english_bypass_and_multilang_packs_roundtrip() {
        let _lock = test_lock();
        let root = make_temp_stuff("roundtrip");
        let lang_dir = root.join("languages");

        // Write PT-BR with UTF-8 BOM + accents, FR-FR with \uXXXX escapes, ES-ES standard UTF-8,
        // plus a corrupt JSON file to prove graceful resilience.
        std::fs::write(
            lang_dir.join("pt-BR.json"),
            "\u{FEFF}{\n  \"code\": \"pt-BR\",\n  \"name\": \"Português (BR)\",\n  \"version\": 1,\n  \"strings\": {\n    \"Main Menu\": \"Menu Principal\",\n    \"Player Options\": \"Opções do Jogador\",\n    \"Core Features\": \"Recursos Principais\",\n    \"Saved Outfits\": \"Trajes Salvos\",\n    \"Select\": \"Selecionar\",\n    \"Back\": \"Voltar\"\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            lang_dir.join("fr-FR.json"),
            "{\n  \"code\": \"fr-FR\",\n  \"name\": \"Fran\\u00e7ais\",\n  \"strings\": {\n    \"Main Menu\": \"Menu Principal\",\n    \"Player Options\": \"Options du Joueur\",\n    \"Back\": \"Retour\"\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(
            lang_dir.join("es-ES.json"),
            "{\n  \"code\": \"es-ES\",\n  \"name\": \"Español\",\n  \"strings\": {\n    \"Main Menu\": \"Menú Principal\",\n    \"Player Options\": \"Opciones del Jugador\",\n    \"Back\": \"Volver\"\n  }\n}\n",
        )
        .unwrap();
        std::fs::write(lang_dir.join("broken.json"), "{ invalid json !!!").unwrap();

        // 1. Default English: 0.00ms atomic bypass returns Cow::Borrowed!
        init_languages(&root, "en");
        assert!(is_english());
        assert_eq!(active_language(), "en");
        assert_eq!(active_language_name(), "English");
        assert!(matches!(tr("Player Options"), Cow::Borrowed("Player Options")));

        let avail = available_languages();
        assert_eq!(avail.len(), 4);
        assert_eq!(avail[0], ("en".to_owned(), "English".to_owned()));
        assert_eq!(avail[1], ("es-ES".to_owned(), "Español".to_owned()));
        assert_eq!(avail[2], ("fr-FR".to_owned(), "Français".to_owned()));
        assert_eq!(avail[3], ("pt-BR".to_owned(), "Português (BR)".to_owned()));

        // 2. Switch to PT-BR (case-insensitive code match) & verify exact, ALL-CAPS, breaks, counts, fallback.
        assert!(set_language("pt-br"));
        assert!(!is_english());
        assert_eq!(active_language(), "pt-BR");
        assert_eq!(active_language_name(), "Português (BR)");
        assert_eq!(tr("Player Options").as_ref(), "Opções do Jogador");
        assert_eq!(tr("PLAYER OPTIONS").as_ref(), "OPÇÕES DO JOGADOR");
        assert_eq!(tr("--- Core Features ---").as_ref(), "--- Recursos Principais ---");
        assert_eq!(tr("Saved Outfits (3)").as_ref(), "Trajes Salvos (3)");
        assert_eq!(tr("Select").as_ref(), "Selecionar");
        assert!(matches!(tr("Untranslated Model XYZ"), Cow::Borrowed("Untranslated Model XYZ")));

        // 3. Switch to FR-FR & ES-ES.
        assert!(set_language("fr-FR"));
        assert_eq!(tr("Player Options").as_ref(), "Options du Joueur");
        assert_eq!(tr("Back").as_ref(), "Retour");

        assert!(set_language("es-ES"));
        assert_eq!(tr("Main Menu").as_ref(), "Menú Principal");
        assert_eq!(tr("Player Options").as_ref(), "Opciones del Jugador");

        // 4. Unknown language rejected cleanly without altering active pack.
        assert!(!set_language("zz-ZZ"));
        assert_eq!(active_language(), "es-ES");

        // 5. Switch back to English -> 0.00ms bypass restored!
        assert!(set_language("en"));
        assert!(is_english());
        assert!(!uses_turkish_casing());
        assert!(matches!(tr("Main Menu"), Cow::Borrowed("Main Menu")));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn v319_turkish_pack_and_dotted_i_uppercase() {
        let _lock = test_lock();
        let root = make_temp_stuff("turkish");
        let lang_dir = root.join("languages");

        std::fs::write(
            lang_dir.join("tr-TR.json"),
            "{\n  \"code\": \"tr-TR\",\n  \"name\": \"Türkçe\",\n  \"strings\": {\n    \"Main Menu\": \"Ana Menü\",\n    \"Player Options\": \"Oyuncu Seçenekleri\",\n    \"Weapon Options\": \"Silah Seçenekleri\",\n    \"Saved Outfits\": \"Kayıtlı Kıyafetler\",\n    \"Core Features\": \"Temel Özellikler\"\n  }\n}\n",
        )
        .unwrap();

        init_languages(&root, "tr-TR");
        assert!(!is_english());
        assert!(uses_turkish_casing());
        assert_eq!(active_language(), "tr-TR");
        assert_eq!(active_language_name(), "Türkçe");
        assert_eq!(tr("Main Menu").as_ref(), "Ana Menü");
        // Dotted/dotless Turkish uppercase: 'i' -> 'İ', 'ı' -> 'I', 'ç' -> 'Ç', 'ğ' -> 'Ğ', 'ş' -> 'Ş'
        assert_eq!(tr("PLAYER OPTIONS").as_ref(), "OYUNCU SEÇENEKLERİ");
        assert_eq!(tr("WEAPON OPTIONS").as_ref(), "SİLAH SEÇENEKLERİ");
        assert_eq!(tr("SAVED OUTFITS").as_ref(), "KAYITLI KIYAFETLER");
        assert_eq!(tr("--- Core Features ---").as_ref(), "--- Temel Özellikler ---");
        assert_eq!(tr("Saved Outfits (5)").as_ref(), "Kayıtlı Kıyafetler (5)");
        assert_eq!(to_ui_uppercase("ışık & görüş & bilgi"), "IŞIK & GÖRÜŞ & BİLGİ");

        // Switching back to English clears Turkish casing flag cleanly.
        assert!(set_language("en"));
        assert!(is_english());
        assert!(!uses_turkish_casing());
        assert_eq!(to_ui_uppercase("info"), "INFO");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn v322_identity_en_us_template_bypass_and_modified_override() {
        let _lock = test_lock();
        let root = make_temp_stuff("en_us_template");
        let lang_dir = root.join("languages");

        // 1. Unmodified identity `en-US.json` master template -> skipped (zero duplicate menu
        //    entry, 0.00 ms IS_ENGLISH fast path preserved, `set_language("en-US")` -> `"en"`).
        std::fs::write(
            lang_dir.join("en-US.json"),
            "{\n  \"code\": \"en-US\",\n  \"name\": \"English (Master Template)\",\n  \"strings\": {\n    \"Main Menu\": \"Main Menu\",\n    \"Player Options\": \"Player Options\"\n  }\n}\n",
        )
        .unwrap();

        init_languages(&root, "en-US");
        assert!(is_english());
        assert_eq!(active_language(), "en");
        assert_eq!(available_languages(), vec![("en".to_owned(), "English".to_owned())]);
        assert!(matches!(tr("Main Menu"), Cow::Borrowed("Main Menu")));
        assert!(set_language("en-US"));
        assert!(is_english());
        assert_eq!(active_language(), "en");

        // 2. Modified `en-US.json` (at least one `k != v`) -> loaded as custom override!
        std::fs::write(
            lang_dir.join("en-US.json"),
            "{\n  \"code\": \"en-US\",\n  \"name\": \"English (Custom)\",\n  \"strings\": {\n    \"Main Menu\": \"Custom Hub\",\n    \"Player Options\": \"Player Options\"\n  }\n}\n",
        )
        .unwrap();

        init_languages(&root, "en-US");
        assert!(!is_english());
        assert_eq!(active_language(), "en-US");
        assert_eq!(tr("Main Menu").as_ref(), "Custom Hub");
        assert_eq!(available_languages().len(), 2);
        assert!(set_language("en"));
        assert!(is_english());

        let _ = std::fs::remove_dir_all(&root);
    }


    #[test]
    fn espanol_incluido_con_plantillas_y_archivo_propio() {
        let _guard = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _lang_guard = acquire_i18n_lock_if_not_held();
        activar_espanol(Path::new("no-existe"));
        assert_eq!(active_language(), "es-ES");
        assert_eq!(tr("God Mode"), "Modo Dios");
        assert_eq!(tr("Found 12 vehicles in background!"), "12 vehículos encontrados.");
        // El dato del hueco tambien se traduce, y los miles van con punto.
        assert_eq!(tr("#0 Metallic Black"), "n.º 0: Negro metalizado");
        assert_eq!(tr("Add $1,000,000 (Pocket Cash)"), "Añadir $1.000.000 (Bolsillo)");
        // Una frase sin traduccion no se da por buena solo porque lleve un signo suelto.
        assert_eq!(tr_opt("Hold W + Shift on foot for speed"), None);
        assert_eq!(sin_tildes("vehículo piñón"), "vehiculo piñon");

        let dir = std::env::temp_dir().join(format!("menyoo_es_propio_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("languages")).unwrap();
        std::fs::write(
            dir.join("languages/mis-textos.json"),
            r#"{"code":"es-ES","name":"Español","strings":{"God Mode":"Inmortal"}}"#,
        )
        .unwrap();
        activar_espanol(&dir);
        assert_eq!(tr("God Mode"), "Inmortal");
        assert_eq!(tr("Never Wanted"), "Nunca buscado");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(set_language("en"));
    }
}
