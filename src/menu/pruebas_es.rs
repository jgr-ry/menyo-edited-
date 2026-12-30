//! Volcado del arbol completo del menu (solo pruebas).
use super::*;

#[test]
fn volcado_menu() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(out) = std::env::var("MENYOO_DUMP") else { return };
    if out.is_empty() { return; }
    let mut s = MenyooState::new();
    s.rvas.loaded = true;
    s.menu_favourites.clear();
    crate::i18n::init_languages(std::path::Path::new("Z:/tmp/d"), "es-ES");
    let mut seen = vec![SubmenuId::MainMenu];
    let mut q = std::collections::VecDeque::from([SubmenuId::MainMenu]);
    let mut txt = String::new();
    while let Some(sub) = q.pop_front() {
        let t = s.submenu_title_for(sub);
        txt += &format!("\n## {sub:?} | {t} | {}\n", crate::i18n::tr(&t));
        for it in s.build_items_for(sub) {
            let r = match &it.right { ItemRight::Slider{text,..} => format!("<{text}>"), ItemRight::Tag(t)=>format!("[{t}]"), ItemRight::ToggleGlobe(_)=>"(on/off)".into(), ItemRight::SubmenuArrow=>">".into(), _=>String::new() };
            txt += &format!("{}\t{}\t{r}\t{}\t{:?}\n", it.label, crate::i18n::tr(&it.label), crate::i18n::tr(&it.description), it.action);
            if let Action::OpenSub(n) = it.action && !seen.contains(&n) { seen.push(n); q.push_back(n); }
        }
    }
    std::fs::write(out, txt).unwrap();
}

fn estado_de_prueba() -> MenyooState {
    // Carpeta propia y vacia: las pruebas originales comparten configuracion y la ensucian.
    let dir = std::env::temp_dir().join(format!("menyoo_es_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("carpeta de pruebas");
    let mut s = MenyooState::new_in_dir(dir);
    s.rvas.loaded = true;
    s.menu_favourites.clear();
    s
}

/// Paginas a las que se llegaba desde los menus originales.
fn arbol_original(s: &MenyooState) -> Vec<SubmenuId> {
    use SubmenuId as M;
    let mut v = vec![
        M::PlayerOptions, M::VehicleOptions, M::WeaponOptions, M::TeleportOptions, M::WorldOptions,
        M::ObjectSpooner, M::CameraVisuals, M::PluginsAndScripts, M::Settings,
    ];
    let mut i = 0;
    while i < v.len() {
        for it in s.build_items_for(v[i]) {
            if let Action::OpenSub(n) = it.action && !v.contains(&n) {
                v.push(n);
            }
        }
        i += 1;
    }
    v
}

#[test]
fn nada_se_pierde_al_reordenar() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let s = estado_de_prueba();
    let mut nuevas: Vec<Action> = Vec::new();
    for sub in s.paginas_alcanzables() {
        nuevas.extend(s.build_items_for(sub).into_iter().map(|it| it.action));
    }
    let mut faltan = Vec::new();
    for sub in arbol_original(&s) {
        for it in s.build_items_for(sub) {
            // El idioma es fijo, asi que su selector sobra; los menus viejos los sustituyen los nuevos.
            if matches!(it.action, Action::None | Action::OpenSub(_) | Action::CycleMenuLanguage) {
                continue;
            }
            if !nuevas.contains(&it.action) {
                faltan.push(format!("{sub:?} / {} / {:?}", it.label, it.action));
            }
        }
    }
    assert!(faltan.is_empty(), "opciones perdidas:\n{}", faltan.join("\n"));
}

#[test]
fn cada_linea_del_menu_encuentra_su_opcion() {
    use super::organizado::{Fila, Pag};
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let s = estado_de_prueba();
    // Solo aparecen con datos del juego, con la arena en marcha o en modo desarrollador.
    let condicionales = [
        "Restart Wave*", "Escalate*", "Stop*", "names.json Missing", "Dump Live Stats*",
        "---Weather Presets", "Developer Tools",
    ];
    let mut malas = Vec::new();
    for &pag in Pag::TODAS {
        for fila in pag.def().filas {
            let (sub, txt, sep) = match *fila {
                Fila::D(m, t) | Fila::N(m, t, _, _) => (m, t, false),
                Fila::Sec(m, t) | Fila::Fin(m, t) => (m, t, true),
                _ => continue,
            };
            let ini = txt.trim_end_matches('*');
            let ok = s.build_items_for(sub).iter().any(|it| {
                it.is_break == sep
                    && if sep || txt.ends_with('*') { it.label.starts_with(ini) } else { it.label == txt }
            });
            if !ok && !condicionales.contains(&txt) {
                malas.push(format!("{pag:?}: {sub:?} -> {txt}"));
            }
        }
        assert!(s.montar_pagina(pag).iter().any(|it| !it.is_break), "{pag:?} sale vacia");
        assert_eq!(SubmenuId::from_stable_key(pag.def().clave), Some(SubmenuId::Pagina(pag)));
    }
    assert!(malas.is_empty(), "lineas sin opcion:\n{}", malas.join("\n"));
    let alcanzables = s.paginas_alcanzables();
    for &pag in Pag::TODAS {
        assert!(alcanzables.contains(&SubmenuId::Pagina(pag)), "no se llega a {pag:?}");
    }
}

#[test]
fn menu_principal_cabe_en_una_pantalla_y_sin_online() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let s = estado_de_prueba();
    let filas = s.build_items_for(SubmenuId::MainMenu);
    assert_eq!(filas.len(), MENU_MAXOP);
    assert_eq!(filas[2].label, "Desbloqueos");
    for sub in s.paginas_alcanzables() {
        assert!(!format!("{sub:?}").starts_with("Coop"), "pagina online: {sub:?}");
    }
}

#[test]
fn todo_el_menu_sale_en_espanol() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = estado_de_prueba();
    s.cfg.developer_mode = false;
    crate::i18n::activar_espanol(std::path::Path::new("no-existe"));
    let mut faltan = std::collections::BTreeSet::new();
    let mut mirar = |donde: &str, t: &str| {
        let letras = t.chars().filter(|c| c.is_alphabetic()).count();
        if letras >= 3 && crate::i18n::tr_opt(t).is_none() {
            faltan.insert(format!("{t:?}\t{donde}"));
        }
    };
    let mut propios: Vec<&str> = Vec::new();
    for &pag in Pag::TODAS {
        propios.push(pag.def().titulo);
        for f in pag.def().filas {
            match *f {
                organizado::Fila::S(t) => propios.push(t),
                organizado::Fila::Ir(a, _, b) | organizado::Fila::Acc(a, _, b) | organizado::Fila::N(_, _, a, b) => propios.extend([a, b]),
                _ => {}
            }
        }
    }
    for sub in s.paginas_alcanzables() {
        let titulo = s.submenu_title_for(sub);
        if !propios.contains(&titulo.as_str()) { mirar(&format!("{sub:?} titulo"), &titulo); }
        for it in s.build_items_for(sub) {
            let d = format!("{sub:?}");
            if !propios.contains(&it.label.as_str()) { mirar(&d, &it.label); }
            if !propios.contains(&it.description.as_str()) { mirar(&d, &it.description); }
            match &it.right {
                ItemRight::Slider { text, .. } | ItemRight::Tag(text) => mirar(&d, text),
                _ => {}
            }
        }
    }
    crate::i18n::set_language("en");
    if let Ok(o) = std::env::var("MENYOO_DUMP") && !o.is_empty() {
        let _ = std::fs::write(format!("{o}.faltan"), faltan.iter().cloned().collect::<Vec<_>>().join("\n"));
    }
    assert!(faltan.is_empty(), "sin traducir ({}):\n{}", faltan.len(), faltan.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn los_avisos_de_las_opciones_salen_en_espanol() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = estado_de_prueba();
    crate::i18n::activar_espanol(std::path::Path::new("no-existe"));
    let mut acciones: Vec<Action> = Vec::new();
    for sub in s.paginas_alcanzables() {
        for it in s.build_items_for(sub) {
            let n = format!("{:?}", it.action);
            if (n.starts_with("Toggle") || n.starts_with("Adjust") || n.starts_with("Cycle")
                || n.starts_with("Max") || n.starts_with("Unlock") || n.starts_with("Give"))
                && !acciones.contains(&it.action)
            {
                acciones.push(it.action);
            }
        }
    }
    assert!(acciones.len() > 200);
    let ingles = [" the ", " your ", "Enable ", " with ", " and ", "Hook", " ON", " OFF", "enabled", "disabled", "Restored"];
    let mut malos = Vec::new();
    for a in acciones {
        s.toasts.clear();
        s.execute(a, 1);
        for t in &s.toasts {
            for txt in [&t.sender, &t.subtitle, &t.body] {
                let visto = crate::i18n::tr(txt);
                if ingles.iter().any(|w| format!(" {visto} ").contains(w)) {
                    malos.push(format!("{a:?}: {visto}"));
                }
            }
        }
    }
    crate::i18n::set_language("en");
    assert!(malos.is_empty(), "avisos en ingles ({}):\n{}", malos.len(), malos.join("\n"));
}

/// Pinta varias paginas a disco para revisarlas a ojo (`MENYOO_DUMP=Z:/ruta/base`).
#[test]
fn capturas() {
    let _g = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(base) = std::env::var("MENYOO_DUMP") else { return };
    if base.is_empty() { return; }
    let mut s = estado_de_prueba();
    crate::i18n::activar_espanol(std::path::Path::new("no-existe"));
    let mut r = crate::render::MenyooRenderer::new();
    let paginas = [
        SubmenuId::MainMenu, SubmenuId::Pagina(Pag::Desbloqueos), SubmenuId::Pagina(Pag::DesArmas),
        SubmenuId::Pagina(Pag::Jugador), SubmenuId::Pagina(Pag::Vehiculos), SubmenuId::Pagina(Pag::Taller),
        SubmenuId::Pagina(Pag::Habilidades), SubmenuId::Pagina(Pag::Mundo),
    ];
    s.open_menu();
    for (i, sub) in paginas.into_iter().enumerate() {
        s.toasts.clear();
        s.stack = if i == 0 { vec![] } else { vec![(SubmenuId::MainMenu, 2)] };
        s.current_sub = sub;
        s.current_op = if i == 0 { 2 } else { 1 };
        if i == 3 { s.execute(Action::ToggleNeverWanted, 0); }
        if i == 4 { s.execute(Action::ToggleVehInvincible, 0); }
        r.render(&s);
        let datos: Vec<u8> = r.canvas.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        std::fs::write(format!("{base}.{i}.bgra"), datos).unwrap();
    }
    std::fs::write(format!("{base}.tam"), format!("{} {}", r.canvas.phys_w, r.canvas.phys_h)).unwrap();
    crate::i18n::set_language("en");
}

/// `keybinds.ini` admite los nombres en espanol, sin tildes, y nunca acciones delicadas.
#[test]
fn teclas_propias_con_nombre_en_espanol() {
    let _i = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let s = estado_de_prueba();
    crate::i18n::activar_espanol(std::path::Path::new("no-existe"));
    assert!(s.resolve_keybind_menu_label("Modo Dios").is_some());
    assert!(s.resolve_keybind_menu_label("todas las armas en el maletero").is_some());
    assert!(s.resolve_keybind_menu_label("Desbloquear todo").is_none());
    crate::i18n::set_language("en");
}

/// Sin mapa, el menu ofrece conseguirlo, y lo que cuenta llega tal cual.
#[test]
fn sin_mapa_se_puede_obtener_desde_el_menu() {
    let _i = crate::TEST_INPUT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = estado_de_prueba();
    s.rvas.loaded = false;
    crate::i18n::activar_espanol(std::path::Path::new("no-existe"));
    let fila = s.build_main_items(SubmenuId::MainMenu, true, false).unwrap().into_iter().find(|i| i.action == Action::ObtenerMapa).expect("fila");
    assert_eq!(fila.label, "Obtener el mapa del juego");
    s.execute(Action::ObtenerMapa, 0);
    let t = s.toasts.last().expect("aviso");
    assert_eq!((t.sender.as_str(), t.subtitle.as_str()), ("Mapa del juego", "No se ha podido"));
    assert!(t.body.contains("exportador_mapa.dll"), "{}", t.body);
    crate::i18n::set_language("en");
}
