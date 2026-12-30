//! Menu reorganizado en espanol (edicion personal, solo modo historia).
//!
//! Aqui se decide COMO se ordena todo. Las funciones en si viven en `player.rs`, `vehicle.rs`,
//! `weapons.rs`, etc.; este archivo solo las coloca en paginas. Para mover una opcion de sitio
//! basta con mover su linea:
//!
//! - `S("Titulo")`                       separador de seccion
//! - `Ir("Texto", destino, "Ayuda")`     entrada que abre otra pagina
//! - `D(Origen, "Etiqueta")`             trae una opcion existente de la pagina `Origen`
//!                                       (si acaba en `*`, vale con que empiece asi)
//! - `N(Origen, "Etiqueta", "Nombre", "Ayuda")`  igual, pero con otro nombre y otra ayuda
//! - `Sec(Origen, "---Titulo")`          trae todas las opciones de esa seccion
//! - `Fin(Origen, "---Titulo")`          trae desde esa seccion hasta el final de la pagina
//! - `Acc("Texto", accion, "Ayuda")`     accion propia de esta edicion
//!
//! La prueba `nada_se_pierde_al_reordenar` comprueba que ninguna funcion original desaparezca.

use super::*;
use Fila::{Acc, D, Fin, Ir, N, S, Sec};
use SubmenuId as M;

/// Paginas nuevas. El orden interno da igual: se enlazan entre ellas con `Ir`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pag {
    Desbloqueos,
    DesProgreso,
    DesDinero,
    DesMapa,
    DesArmas,
    DesVehiculos,
    DesObjetos,
    DesPuertas,
    DesMisiones,
    DesTaller,
    DesRopa,
    DesPersonajes,
    DesReputacion,
    Jugador,
    Proteccion,
    Policia,
    Movimiento,
    Estado,
    Habilidades,
    Animaciones,
    Apariencia,
    Ropa,
    Conjuntos,
    Bolsas,
    Cuerpo,
    Dinero,
    DineroMeter,
    DineroQuitar,
    DineroLimites,
    Vehiculos,
    Taller,
    Pintura,
    ColoresRapidos,
    Neon,
    Ruedas,
    Acabado,
    Rendimiento,
    LucesMotor,
    Acceso,
    Armas,
    Disparo,
    Reglas,
    Npc,
    Guardaespaldas,
    NpcCercano,
    CatalogoNpc,
    Teletransporte,
    Mundo,
    Clima,
    Cielo,
    Hora,
    Velocidad,
    Trafico,
    Diversion,
    Arena,
    Camara,
    TerceraPersona,
    Graficos,
    Ajustes,
    AjustesMenu,
}

pub enum Fila {
    S(&'static str),
    Ir(&'static str, SubmenuId, &'static str),
    D(SubmenuId, &'static str),
    N(SubmenuId, &'static str, &'static str, &'static str),
    Sec(SubmenuId, &'static str),
    Fin(SubmenuId, &'static str),
    Acc(&'static str, Action, &'static str),
}

pub struct DefPagina {
    /// Clave estable para `MenuFavourites.tsv`.
    pub clave: &'static str,
    pub titulo: &'static str,
    /// Al entrar, se refrescan los datos en vivo como si se abriera esta pagina original.
    pub como: Option<SubmenuId>,
    pub filas: &'static [Fila],
}

const fn def(
    clave: &'static str,
    titulo: &'static str,
    como: Option<SubmenuId>,
    filas: &'static [Fila],
) -> DefPagina {
    DefPagina { clave, titulo, como, filas }
}

const fn p(pag: Pag) -> SubmenuId {
    SubmenuId::Pagina(pag)
}

impl Pag {
    pub const TODAS: &'static [Pag] = &[
        Pag::Desbloqueos, Pag::DesProgreso, Pag::DesDinero, Pag::DesMapa, Pag::DesArmas,
        Pag::DesVehiculos, Pag::DesObjetos, Pag::DesPuertas, Pag::DesMisiones, Pag::DesTaller,
        Pag::DesRopa, Pag::DesPersonajes, Pag::DesReputacion, Pag::Jugador, Pag::Proteccion, Pag::Policia,
        Pag::Movimiento, Pag::Estado, Pag::Habilidades, Pag::Animaciones, Pag::Apariencia,
        Pag::Ropa, Pag::Conjuntos, Pag::Bolsas, Pag::Cuerpo, Pag::Dinero, Pag::DineroMeter,
        Pag::DineroQuitar, Pag::DineroLimites, Pag::Vehiculos, Pag::Taller, Pag::Pintura,
        Pag::ColoresRapidos, Pag::Neon, Pag::Ruedas, Pag::Acabado, Pag::Rendimiento,
        Pag::LucesMotor, Pag::Acceso, Pag::Armas, Pag::Disparo, Pag::Reglas, Pag::Npc,
        Pag::Guardaespaldas, Pag::NpcCercano, Pag::CatalogoNpc, Pag::Teletransporte, Pag::Mundo,
        Pag::Clima, Pag::Cielo, Pag::Hora, Pag::Velocidad, Pag::Trafico, Pag::Diversion,
        Pag::Arena, Pag::Camara, Pag::TerceraPersona, Pag::Graficos, Pag::Ajustes,
        Pag::AjustesMenu,
    ];

    pub const fn def(self) -> &'static DefPagina {
        match self {
            Pag::Desbloqueos => &DESBLOQUEOS,
            Pag::DesProgreso => &DES_PROGRESO,
            Pag::DesDinero => &DES_DINERO,
            Pag::DesMapa => &DES_MAPA,
            Pag::DesArmas => &DES_ARMAS,
            Pag::DesVehiculos => &DES_VEHICULOS,
            Pag::DesObjetos => &DES_OBJETOS,
            Pag::DesPuertas => &DES_PUERTAS,
            Pag::DesMisiones => &DES_MISIONES,
            Pag::DesTaller => &DES_TALLER,
            Pag::DesRopa => &DES_ROPA,
            Pag::DesPersonajes => &DES_PERSONAJES,
            Pag::DesReputacion => &DES_REPUTACION,
            Pag::Jugador => &JUGADOR,
            Pag::Proteccion => &PROTECCION,
            Pag::Policia => &POLICIA,
            Pag::Movimiento => &MOVIMIENTO,
            Pag::Estado => &ESTADO,
            Pag::Habilidades => &HABILIDADES,
            Pag::Animaciones => &ANIMACIONES,
            Pag::Apariencia => &APARIENCIA,
            Pag::Ropa => &ROPA,
            Pag::Conjuntos => &CONJUNTOS,
            Pag::Bolsas => &BOLSAS,
            Pag::Cuerpo => &CUERPO,
            Pag::Dinero => &DINERO,
            Pag::DineroMeter => &DINERO_METER,
            Pag::DineroQuitar => &DINERO_QUITAR,
            Pag::DineroLimites => &DINERO_LIMITES,
            Pag::Vehiculos => &VEHICULOS,
            Pag::Taller => &TALLER,
            Pag::Pintura => &PINTURA,
            Pag::ColoresRapidos => &COLORES_RAPIDOS,
            Pag::Neon => &NEON,
            Pag::Ruedas => &RUEDAS,
            Pag::Acabado => &ACABADO,
            Pag::Rendimiento => &RENDIMIENTO,
            Pag::LucesMotor => &LUCES_MOTOR,
            Pag::Acceso => &ACCESO,
            Pag::Armas => &ARMAS,
            Pag::Disparo => &DISPARO,
            Pag::Reglas => &REGLAS,
            Pag::Npc => &NPC,
            Pag::Guardaespaldas => &GUARDAESPALDAS,
            Pag::NpcCercano => &NPC_CERCANO,
            Pag::CatalogoNpc => &CATALOGO_NPC,
            Pag::Teletransporte => &TELETRANSPORTE,
            Pag::Mundo => &MUNDO,
            Pag::Clima => &CLIMA,
            Pag::Cielo => &CIELO,
            Pag::Hora => &HORA,
            Pag::Velocidad => &VELOCIDAD,
            Pag::Trafico => &TRAFICO,
            Pag::Diversion => &DIVERSION,
            Pag::Arena => &ARENA,
            Pag::Camara => &CAMARA,
            Pag::TerceraPersona => &TERCERA_PERSONA,
            Pag::Graficos => &GRAFICOS,
            Pag::Ajustes => &AJUSTES,
            Pag::AjustesMenu => &AJUSTES_MENU,
        }
    }
}

// ============================================================================
// DESBLOQUEOS
// ============================================================================

static DESBLOQUEOS: DefPagina = def("es_desbloqueos", "Desbloqueos", None, &[
    S("---Todo de una vez---"),
    Acc("Desbloquear todo", Action::DesbloquearTodo,
        "Banco, talleres, límites, mapa, atributos, armas, coches, puertas y herramientas."),
    S("---Tu personaje---"),
    Ir("Habilidades y progreso", p(Pag::DesProgreso), "Atributos, gimnasio y barras al máximo."),
    Ir("Ropa, peinados y tatuajes", p(Pag::DesRopa), "Todas las prendas, conjuntos, peinados y tatuajes."),
    Ir("Personajes y animales", p(Pag::DesPersonajes), "Juega con cualquier persona o animal del juego."),
    Ir("Reputación e historial", p(Pag::DesReputacion), "Karma, relación de pareja, delitos y recompensas."),
    S("---Dinero y equipo---"),
    Ir("Banco, talleres y límites", p(Pag::DesDinero), "Cuenta bancaria, talleres de coches y topes de dinero."),
    Ir("Armas y accesorios", p(Pag::DesArmas), "Todas las armas, accesorios y zonas donde usarlas."),
    Ir("Objetos y herramientas", p(Pag::DesObjetos), "Herramientas de atraco, botiquines y bolsas."),
    S("---Vehículos---"),
    Ir("Coches cerrados y propiedad", p(Pag::DesVehiculos), "Abre cualquier coche, puentéalo y hazlo tuyo."),
    Ir("Mejoras y piezas del taller", p(Pag::DesTaller), "Todas las mejoras, incluidas las piezas ocultas."),
    S("---El mundo---"),
    Ir("Mapa y lugares", p(Pag::DesMapa), "Mapa sin niebla y todos los sitios del juego."),
    Ir("Puertas e interiores", p(Pag::DesPuertas), "Puertas cerradas, cámaras acorazadas e interiores."),
    Ir("Misiones", p(Pag::DesMisiones), "Cualquier capítulo, saltar fases y reiniciar."),
]);

static DES_PROGRESO: DefPagina = def("es_des_progreso", "Desbloqueos: progreso", Some(M::BodyProfiles), &[
    S("---Al máximo en un clic---"),
    N(M::BodyProfiles, "Max All RPG Attributes*", "Todos los atributos a nivel 10",
        "Fuerza, temple, instinto, salud, resistencia y concentración a nivel 10."),
    N(M::BodyProfiles, "Max All Gym Stats*", "Gimnasio al máximo (nivel 5)",
        "Músculo, cardio y concentración a 5. Cambia también el físico del personaje."),
    N(M::PlayerMovement, "Max All Stats", "Llenar todas las barras",
        "Salud, chaleco, resistencia, núcleos y habilidad especial al máximo."),
    N(M::BodyProfiles, "Repair Combat Focus", "Reparar la concentración de combate",
        "Arregla la barra de concentración si se ha quedado bloqueada y la rellena."),
    S("---Sin esperas---"),
    N(M::BodyProfiles, "No Gym Workout Cooldown", "Entrenar sin esperas",
        "Quita el tiempo de espera del gimnasio para poder entrenar sin parar."),
    N(M::BodyProfiles, "Clear All Workout Cooldowns", "Borrar esperas pendientes",
        "Pone a cero las esperas de entrenamiento que tengas ahora mismo."),
    S("---Más control---"),
    Ir("Ajustar nivel a nivel", p(Pag::Habilidades), "Sube o baja cada atributo por separado."),
]);

static DES_DINERO: DefPagina = def("es_des_dinero", "Desbloqueos: banco y límites", Some(M::CashEditor), &[
    S("---Banco y negocios---"),
    N(M::CashEditor, "Unlock Bank & Workshops", "Desbloquear banco y talleres",
        "Activa la cuenta corriente, los ahorros del teléfono y los talleres de coches."),
    N(M::CashEditor, "Unlock Cash Caps*", "Quitar el tope de dinero",
        "Sube el máximo que puedes llevar y ahorrar según tu capítulo. Se puede deshacer."),
    N(M::CashEditor, "Free Purchases", "Comprar gratis",
        "Las compras en tiendas no te restan dinero mientras esté activado."),
    S("---Más control---"),
    Ir("Elegir los límites", p(Pag::DineroLimites), "Pon tú la cifra máxima de efectivo y de ahorros."),
    Ir("Añadir dinero", p(Pag::DineroMeter), "Mete dinero en la cuenta que elijas."),
]);

static DES_MAPA: DefPagina = def("es_des_mapa", "Desbloqueos: mapa y lugares", Some(M::TeleportOptions), &[
    S("---Mapa---"),
    N(M::WorldOptions, "Reveal Full Map", "Descubrir todo el mapa",
        "Quita la niebla del mapa de pausa y del minimapa. Se queda guardado."),
    N(M::WorldOptions, "Reset Map Fog", "Volver a poner la niebla",
        "Deja el mapa sin descubrir, como al empezar la partida."),
    S("---Ir a cualquier sitio---"),
    Ir("Todos los lugares", M::TeleportMetro, "Pisos francos, tiendas, talleres, aeropuertos y más."),
    Ir("Atlas y mis sitios guardados", M::TeleportBookmarks, "Todos los puntos del mapa y los que guardes tú."),
    D(M::TeleportOptions, "Nearest Map POI"),
]);

static DES_PUERTAS: DefPagina = def("es_des_puertas", "Desbloqueos: puertas", None, &[
    S("---Puertas---"),
    N(M::WorldOptions, "Unlock Nearby Doors", "Abrir puertas cercanas (25 m)",
        "Desbloquea y abre puertas, verjas y cámaras acorazadas a tu alrededor."),
    N(M::WorldOptions, "Auto-Unlock Doors", "Abrir puertas al acercarte",
        "Todas las puertas cerradas se van abriendo solas a tu paso."),
    S("---Interiores---"),
    N(M::VehicleOwnership, "Enter RV Interior", "Entrar en la autocaravana más cercana",
        "Te mete en el interior de la autocaravana que tengas más cerca."),
    N(M::WeaponCombatMod, "Prevent Shop*", "Que no te cierren las tiendas",
        "Las tiendas y los pisos francos siguen abiertos aunque se asusten."),
    N(M::PlayerMovement, "Fix World Prompts", "Reactivar los botones de acción",
        "Si no te sale el aviso de abrir, comprar o entrar, esto lo arregla."),
]);

static DES_MISIONES: DefPagina = def("es_des_misiones", "Desbloqueos: misiones", Some(M::MissionLauncher), &[
    S("---Jugar cualquiera---"),
    Ir("Lista de misiones", M::MissionLauncher, "Misiones de cualquier capítulo, aunque no hayas llegado."),
    D(M::MissionLauncher, "Launch Next Shuffled*"),
    Sec(M::MissionLauncher, "---Active Mission Controls"),
    D(M::MissionLauncher, "Abort / Exit*"),
    S("---Personajes protegidos---"),
    N(M::WeaponCombatMod, "Hurt Protected NPCs", "Quitar la inmunidad a los personajes",
        "Los personajes de la historia y de los clubes dejan de ser intocables."),
]);

static DES_ARMAS: DefPagina = def("es_des_armas", "Desbloqueos: armas", Some(M::WeaponAttachments), &[
    S("---Conseguir armas---"),
    N(M::WeaponLoadouts, "Unlock All Weapons in Trunk*", "Todas las armas en el maletero",
        "Llena el maletero de tu coche personal con todas las armas del juego."),
    N(M::WeaponLoadouts, "Pull Trunk Weapons*", "Pasar las armas del maletero a la mano",
        "Mueve las armas guardadas en el maletero a tu rueda de armas."),
    N(M::WeaponOptions, "Balanced Loadout", "Equipo completo equilibrado",
        "Te da 12 armas: pistolas, subfusiles, fusiles y armamento pesado."),
    Ir("Elegir arma a arma", M::WeaponBrowser, "Busca cualquier arma y equípala con un clic."),
    S("---Accesorios---"),
    Ir("Miras, silenciadores y munición", M::WeaponAttachments, "Todos los accesorios del arma que llevas en la mano."),
    S("---Usarlas donde quieras---"),
    N(M::WeaponOptions, "Weapons in Interiors", "Armas en interiores",
        "Permite sacar y disparar armas en clubes, pisos francos e interiores."),
    N(M::WeaponCombatMod, "All-Weapons Drive-By", "Disparar cualquier arma desde el coche",
        "Fusiles, escopetas y armas pesadas también desde dentro del vehículo."),
    N(M::WeaponCombatMod, "Prevent Shop*", "Que no te cierren las tiendas",
        "Las tiendas y los pisos francos siguen abiertos aunque se asusten."),
]);

static DES_VEHICULOS: DefPagina = def("es_des_vehiculos", "Desbloqueos: coches", Some(M::VehicleOwnership), &[
    S("---Abrir cualquier coche---"),
    N(M::VehicleOwnership, "Unlock All Cars", "Coches siempre abiertos",
        "Abre las puertas y quita el inmovilizador de los coches cercanos (14 m)."),
    N(M::VehicleOwnership, "Hotwire Nearest Car", "Puentear el coche más cercano",
        "Quita ahora mismo el cierre y el inmovilizador del coche más próximo."),
    N(M::VehicleOwnership, "Grant Key Cloner", "Conseguir el clonador de llaves",
        "Te da para siempre el clonador de llaves y las ganzúas."),
    S("---Quedártelo---"),
    N(M::VehicleOwnership, "Register / Claim*", "Hacer mío este coche",
        "Quita alarma y rastreador, lo registra a tu nombre y evita que desaparezca."),
    N(M::VehicleOwnership, "Auto-Claim Spawns", "Hacer míos los que genere",
        "Los coches que saques con el menú pasan a ser tuyos automáticamente."),
    N(M::VehicleOwnership, "Auto-Strip Trackers", "Quitar rastreadores siempre",
        "Al subir a un coche, se quita el rastreador y se para la cuenta atrás."),
    S("---Conseguir más---"),
    Ir("Generar cualquier vehículo", M::VehicleSpawner, "Coches, motos, barcos, aviones y helicópteros."),
]);

static DES_TALLER: DefPagina = def("es_des_taller", "Desbloqueos: taller", Some(M::VehicleLscMods), &[
    S("---Todas las mejoras---"),
    N(M::VehicleCustoms, "Max Upgrade & Repair*", "Mejorar el coche al máximo",
        "Pone todas las mejoras de rendimiento y carrocería, y lo repara."),
    N(M::VehicleCustoms, "Max Performance Only", "Solo rendimiento al máximo",
        "Motor, frenos y demás al máximo sin cambiar el aspecto del coche."),
    S("---Piezas---"),
    N(M::VehicleLscMods, "Show Hidden*", "Enseñar piezas ocultas",
        "Muestra en el taller las categorías de piezas que el juego no enseña."),
    Ir("Elegir pieza a pieza", M::VehicleLscMods, "Alerones, parachoques, escapes, motor, vinilos y más."),
    S("---Kits---"),
    D(M::VehicleTechSystems, "Turbo Tuning"),
    D(M::VehicleTechSystems, "Nitrous System"),
    D(M::VehicleTechSystems, "Hydraulics Kit"),
    D(M::VehicleTechSystems, "Subwoofer System"),
    D(M::VehicleTechSystems, "Xenon Headlights"),
    D(M::VehicleTechSystems, "Fire Retardant"),
]);

static DES_ROPA: DefPagina = def("es_des_ropa", "Desbloqueos: ropa y tatuajes", Some(M::WardrobeOutfits), &[
    S("---Ropa---"),
    Ir("Todas las prendas y peinados", M::WardrobeItemsBrowser, "Cualquier prenda, peinado o accesorio, sin pasar por la tienda."),
    Ir("Todos los conjuntos de la historia", p(Pag::Conjuntos), "Todos los conjuntos que trae el juego."),
    Ir("Todas las mochilas y bolsas", p(Pag::Bolsas), "Equipa cualquier mochila, bolsa o maletín."),
    S("---Tatuajes---"),
    Ir("Todos los tatuajes", M::TattooStudio, "Cualquier tatuaje del juego, por zona del cuerpo."),
]);

static DES_PERSONAJES: DefPagina = def("es_des_personajes", "Desbloqueos: personajes", Some(M::PlayerModelChanger), &[
    S("---Jugar como otro---"),
    Ir("Cualquier personaje", M::PlayerModelChanger, "Personajes de la historia, policías, transeúntes..."),
    Ir("Cualquier animal", M::PlayAsAnimals, "Perros, caimanes, tiburones, pájaros y mucho más."),
    S("---Volver al tuyo---"),
    D(M::PlayerModelChanger, "Restore Original Character"),
    D(M::PlayerModelChanger, "Restore Male Lead"),
    D(M::PlayerModelChanger, "Restore Female Lead"),
]);

static DES_REPUTACION: DefPagina = def("es_des_reputacion", "Desbloqueos: reputación", Some(M::CriminalProfile), &[
    S("---Karma---"),
    D(M::CriminalProfile, "Live Karma*"),
    D(M::CriminalProfile, "Clear Irredeemable*"),
    D(M::CriminalProfile, "Pinned Karma Rank*"),
    D(M::CriminalProfile, "Pin Karma to Selected Level"),
    S("---Relación---"),
    D(M::CriminalProfile, "Live Relationship"),
    D(M::CriminalProfile, "Relationship Status Mode"),
    D(M::CriminalProfile, "Lock Relationship Status"),
    S("---Antecedentes---"),
    D(M::CriminalProfile, "Reset Criminal Record*"),
    D(M::SurvivalCores, "Clear Bounty & Heat"),
    D(M::PlayerOptions, "Wipe Heat"),
    S("---Más control---"),
    Ir("Relación y karma al detalle", M::CriminalProfile, "Todas las opciones de relación, karma e historial."),
]);

static DES_OBJETOS: DefPagina = def("es_des_objetos", "Desbloqueos: objetos", Some(M::InventoryItems), &[
    S("---Lotes---"),
    N(M::InventoryItems, "Give Tools & Heist Gear Kit", "Herramientas de atraco",
        "Inhibidores, ganzúas, cizallas, clonador de llaves y cambiador de matrículas."),
    N(M::InventoryItems, "Give Buffs & Meds Pack", "Botiquines y estimulantes",
        "Botiquines, estimulantes y objetos de recuperación."),
    N(M::InventoryItems, "Give All in Category*", "Todos los objetos de la categoría",
        "Te da hasta 48 objetos de la categoría elegida aquí debajo."),
    D(M::InventoryItems, "Item Category"),
    D(M::InventoryItems, "Grant Quantity"),
    S("---Más control---"),
    Ir("Mochilas y bolsas", p(Pag::Bolsas), "Equipa cualquier mochila, bolsa o maletín."),
    Ir("Elegir objeto a objeto", M::InventoryItems, "Busca y consigue cualquier objeto del juego."),
]);

// ============================================================================
// JUGADOR
// ============================================================================

static JUGADOR: DefPagina = def("es_jugador", "Jugador", None, &[
    S("---Lo más usado---"),
    D(M::PlayerOptions, "Heal & Refill"),
    D(M::PlayerOptions, "God Mode"),
    D(M::PlayerOptions, "Infinite Stamina"),
    D(M::PlayerOptions, "Never Wanted"),
    D(M::PlayerOptions, "Invisibility"),
    S("---Apartados---"),
    Ir("Protección", p(Pag::Proteccion), "Inmunidades, golpes, caídas y salud infinita."),
    Ir("Policía", p(Pag::Policia), "Estrellas, testigos, recompensas y tiempo de respuesta."),
    Ir("Movimiento", p(Pag::Movimiento), "Correr, nadar, saltar, volar y posturas."),
    Ir("Hambre, cansancio y limpieza", p(Pag::Estado), "Mantén al personaje descansado, comido y limpio."),
    Ir("Habilidades y gimnasio", p(Pag::Habilidades), "Atributos, forma física y estadísticas."),
    Ir("Relación y karma", M::CriminalProfile, "Relación con tu pareja, karma e historial."),
    D(M::PlayerOptions, "Inventory (*"),
    Ir("Animaciones y gestos", p(Pag::Animaciones), "Bailes, posturas, andares y acciones."),
    S("---Si algo se queda pillado---"),
    D(M::PlayerMovement, "Unstick Player"),
    D(M::PlayerMovement, "Fix World Prompts"),
]);

static PROTECCION: DefPagina = def("es_proteccion", "Protección", None, &[
    S("---Salud---"),
    D(M::PlayerOptions, "God Mode"),
    D(M::SurvivalCores, "Infinite Cores"),
    D(M::SurvivalCores, "Refill All Cores"),
    D(M::SurvivalCores, "Infinite Focus"),
    D(M::SurvivalCores, "Partner God Mode"),
    Sec(M::PlayerProofs, "---Individual Damage Proofs"),
    D(M::SurvivalCores, "Bulletproof in Cars"),
    D(M::SurvivalCores, "Never Drown"),
    S("---Golpes y caídas---"),
    D(M::PlayerMovement, "No Ragdoll"),
    D(M::PlayerMovement, "Unflinchable"),
    D(M::SurvivalCores, "No Melee Knockout"),
    D(M::SurvivalCores, "Never Lose Hat"),
]);

static POLICIA: DefPagina = def("es_policia", "Policía", None, &[
    S("---Nivel de búsqueda---"),
    D(M::PlayerOptions, "Never Wanted"),
    D(M::PlayerOptions, "Wanted Level"),
    D(M::PlayerOptions, "Lock Wanted Level"),
    D(M::PlayerOptions, "Always Unidentified*"),
    D(M::PlayerOptions, "Wipe Heat"),
    D(M::SurvivalCores, "Clear Bounty & Heat"),
    S("---Que nadie te denuncie---"),
    D(M::PlayerOptions, "Ignored By Everyone"),
    D(M::SurvivalCores, "No Witnesses"),
    D(M::SurvivalCores, "CCTV Stealth Shield"),
    D(M::SurvivalCores, "No Civilian Panic"),
    D(M::PlayerOptions, "Police Response Delay"),
    S("---Historial---"),
    D(M::CriminalProfile, "Reset Criminal Record*"),
]);

static MOVIMIENTO: DefPagina = def("es_movimiento", "Movimiento", None, &[
    S("---Velocidad y salto---"),
    D(M::PlayerMovement, "Fast Run"),
    D(M::PlayerMovement, "Fast Swim"),
    Acc("Súper salto", Action::ToggleSuperJump, "Salta muchísimo más alto al ir a pie."),
    D(M::CameraInput, "Auto-Sprint Hold"),
    S("---Volar---"),
    D(M::CameraVisuals, "Noclip Flight"),
    D(M::CameraFreeCam, "Camera Fly Speed"),
    Ir("Teclas de vuelo", M::SettingsFreeCamBinds, "Cambia las teclas para volar y mover la cámara libre."),
    S("---Posturas---"),
    D(M::SurvivalCores, "Force Stealth Stance"),
    D(M::PlayerAnimations, "Hold Crouch -> Prone*"),
    D(M::PlayerMovement, "Drunk Mode"),
    D(M::PlayerMovement, "Force Ragdoll"),
    D(M::PlayerMovement, "Use Scenario"),
]);

static ESTADO: DefPagina = def("es_estado", "Hambre, cansancio y limpieza", None, &[
    S("---Hambre y cansancio---"),
    D(M::PlayerMovement, "Disable Hunger & Tiredness"),
    D(M::PlayerMovement, "Clear Fatigue"),
    S("---Limpieza---"),
    D(M::PlayerMovement, "Fresh Face"),
    D(M::SurvivalCores, "Clean Blood & Dirt"),
    D(M::PlayerMovement, "Auto-Clean"),
    D(M::SurvivalCores, "Keep Dirt & Blood"),
]);

static HABILIDADES: DefPagina = def("es_habilidades", "Habilidades y gimnasio", Some(M::BodyProfiles), &[
    S("---Al máximo en un clic---"),
    D(M::BodyProfiles, "Max All RPG Attributes*"),
    D(M::BodyProfiles, "Max All Gym Stats*"),
    D(M::PlayerMovement, "Max All Stats"),
    S("---Atributos (0 a 10)---"),
    D(M::BodyProfiles, "Attr: Strength*"),
    D(M::BodyProfiles, "Attr: Grit*"),
    D(M::BodyProfiles, "Attr: Instinct*"),
    D(M::BodyProfiles, "Attr: Max Health*"),
    D(M::BodyProfiles, "Attr: Max Stamina*"),
    D(M::BodyProfiles, "Attr: Focus*"),
    D(M::BodyProfiles, "Repair Combat Focus"),
    S("---Gimnasio (1 a 5)---"),
    D(M::BodyProfiles, "Gym Muscle*"),
    D(M::BodyProfiles, "Gym Cardio*"),
    D(M::BodyProfiles, "Gym Focus*"),
    D(M::BodyProfiles, "Gym Fat*"),
    D(M::BodyProfiles, "No Gym Workout Cooldown"),
    D(M::BodyProfiles, "Clear All Workout Cooldowns"),
    S("---Estadísticas de la partida---"),
    D(M::BodyProfiles, "Refresh Live Stats*"),
    D(M::BodyProfiles, "Browse Live Stats*"),
    D(M::BodyProfiles, "Dump Live Stats*"),
]);

static ANIMACIONES: DefPagina = def("es_animaciones", "Animaciones y gestos", None, &[
    D(M::PlayerAnimations, "Animation Player*"),
    D(M::PlayerAnimations, "Walk & Movement Styles"),
    D(M::PlayerAnimations, "Movement Animation Style"),
    Sec(M::PlayerAnimations, "---World Scenarios"),
    S("---Personaje transformado---"),
    D(M::PlayerAnimations, "Attack / Bite*"),
    D(M::PlayerAnimations, "Speak / Bark*"),
]);

// ============================================================================
// APARIENCIA
// ============================================================================

static APARIENCIA: DefPagina = def("es_apariencia", "Apariencia", None, &[
    S("---Quién eres---"),
    Ir("Cambiar de personaje", M::PlayerModelChanger, "Juega con cualquier personaje o transeúnte del juego."),
    Ir("Ser un animal", M::PlayAsAnimals, "Perros, caimanes, tiburones, pájaros y mucho más."),
    S("---Ropa y tatuajes---"),
    Ir("Ropa", p(Pag::Ropa), "Prendas sueltas, probador, texturas y copiar ropa."),
    D(M::WardrobeOutfits, "Saved Outfits*"),
    Ir("Mochilas y bolsas", p(Pag::Bolsas), "Equipa cualquier mochila, bolsa o maletín."),
    D(M::PlayerAppearance, "Tattoo Studio"),
    S("---Cuerpo---"),
    Ir("Cuerpo", p(Pag::Cuerpo), "Grasa, músculo, altura, proporciones y tamaño."),
    S("---Rápido---"),
    D(M::PlayerAppearance, "Randomize Wardrobe"),
    D(M::PlayerAppearance, "Fresh Face"),
    D(M::PlayerAppearance, "Nightlife & Party"),
]);

static ROPA: DefPagina = def("es_ropa", "Ropa", Some(M::WardrobeOutfits), &[
    S("---Vestirse---"),
    D(M::WardrobeOutfits, "Clothing, Hair & Accessories*"),
    Ir("Conjuntos de la historia", p(Pag::Conjuntos), "Todos los conjuntos que trae el juego."),
    D(M::WardrobeOutfits, "Save Current Outfit*"),
    S("---Probador---"),
    D(M::WardrobeOutfits, "Front-Facing Preview Camera"),
    D(M::WardrobeOutfits, "Lock Custom Hair*"),
    S("---Copiar ropa---"),
    D(M::WardrobeOutfits, "Take Nearest NPC*"),
    D(M::WardrobeOutfits, "Clothing Part Saver*"),
    D(M::WardrobeOutfits, "Wear Character Appearance*"),
    Sec(M::WardrobeOutfits, "---Variation Randomizer"),
    S("---Quitar ropa---"),
    D(M::WardrobeOutfits, "Strip All Clothes*"),
    D(M::WardrobeOutfits, "Underwear Only*"),
    D(M::WardrobeOutfits, "Restore Pre-Strip*"),
    S("---Avanzado---"),
    D(M::WardrobeOutfits, "Apply Component Hash*"),
]);

static CONJUNTOS: DefPagina = def("es_conjuntos", "Conjuntos de la historia", Some(M::WardrobeOutfits), &[
    Fin(M::WardrobeOutfits, "---Story Mode Outfits"),
]);

static BOLSAS: DefPagina = def("es_bolsas", "Mochilas y bolsas", None, &[
    Sec(M::InventoryItems, "---Backpacks"),
]);

static CUERPO: DefPagina = def("es_cuerpo", "Cuerpo", Some(M::BodyProfiles), &[
    S("---Forma---"),
    D(M::BodyProfiles, "Body, Fat & Muscle Presets"),
    D(M::BodyProfiles, "Granular Body Morphs*"),
    D(M::BodyProfiles, "Official Body Shape Preset"),
    D(M::BodyProfiles, "Metabolic Rate*"),
    S("---Tamaño y transparencia---"),
    D(M::BodyProfiles, "Character Height*"),
    D(M::PlayerSuperpowers, "Player Scale*"),
    D(M::PlayerSuperpowers, "Player Opacity*"),
]);

// ============================================================================
// DINERO
// ============================================================================

static DINERO: DefPagina = def("es_dinero", "Dinero", Some(M::CashEditor), &[
    S("---Cuánto tienes---"),
    D(M::CashEditor, "Pocket Cash"),
    D(M::CashEditor, "Checking (BuckMe)"),
    D(M::CashEditor, "Phone Savings"),
    D(M::CashEditor, "Safe / Stash Bag"),
    D(M::CashEditor, "Total Net Cash"),
    D(M::CashEditor, "Refresh Balances"),
    S("---Mover dinero---"),
    Ir("Añadir dinero", p(Pag::DineroMeter), "Mete dinero en la cuenta que elijas."),
    Ir("Quitar dinero", p(Pag::DineroQuitar), "Saca dinero o vacía una cuenta."),
    Ir("Límites", p(Pag::DineroLimites), "Topes de efectivo y de ahorros."),
    S("---Gastar sin gastar---"),
    D(M::CashEditor, "Free Purchases"),
    D(M::CashEditor, "Lock Cash"),
    D(M::CashEditor, "Lock Wallet*"),
    D(M::CashEditor, "Lock BuckMe*"),
    S("---Banco---"),
    D(M::CashEditor, "Unlock Bank & Workshops"),
    D(M::CashEditor, "Repair BuckMe Accounts"),
]);

static DINERO_METER: DefPagina = def("es_dinero_meter", "Añadir dinero", Some(M::CashEditor), &[
    Sec(M::CashEditor, "---Add Cash"),
]);

static DINERO_QUITAR: DefPagina = def("es_dinero_quitar", "Quitar dinero", Some(M::CashEditor), &[
    D(M::CashEditor, "Cash Account"),
    Sec(M::CashEditor, "---Remove Cash"),
]);

static DINERO_LIMITES: DefPagina = def("es_dinero_limites", "Límites de dinero", Some(M::CashEditor), &[
    D(M::CashEditor, "Unlock Cash Caps*"),
    S("---Efectivo---"),
    D(M::CashEditor, "Cash Cap Limit"),
    D(M::CashEditor, "Set Custom Cash Cap*"),
    S("---Ahorros---"),
    D(M::CashEditor, "Phone Savings Cap"),
    D(M::CashEditor, "Set Custom Savings Cap*"),
    S("---Reparar---"),
    D(M::CashEditor, "Repair Overflowed*"),
]);

// ============================================================================
// VEHICULOS
// ============================================================================

static VEHICULOS: DefPagina = def("es_vehiculos", "Vehículos", Some(M::VehicleOptions), &[
    S("---Conseguir uno---"),
    Ir("Generar vehículo", M::VehicleSpawner, "Coches, motos, barcos, aviones y helicópteros."),
    Ir("Mis vehículos guardados", M::SavedVehicles, "Guarda tu coche tuneado y vuelve a sacarlo."),
    S("---El que llevas---"),
    D(M::VehicleOptions, "Fix & Clean"),
    D(M::VehicleOptions, "Flip Upright"),
    D(M::VehicleOptions, "God Mode"),
    D(M::VehicleOptions, "Infinite Fuel"),
    D(M::VehicleOptions, "Seatbelt"),
    D(M::VehicleOptions, "Delete Vehicle"),
    S("---Apartados---"),
    Ir("Taller", p(Pag::Taller), "Pintura, piezas, neón, ruedas, matrícula y cristales."),
    Ir("Potencia y conducción", p(Pag::Rendimiento), "Potencia, velocidad máxima, agarre, nitro y frenos."),
    Ir("Piloto automático y marchas", M::VehicleDrivingAi, "Conduce solo, cambio manual y velocímetro."),
    Ir("Luces, gasolina y motor", p(Pag::LucesMotor), "Faros, sirena, depósito, motor y radio."),
    Ir("Abrir, robar y registrar", p(Pag::Acceso), "Coches cerrados, rastreadores y propiedad."),
]);

static TALLER: DefPagina = def("es_taller", "Taller", Some(M::VehicleCustoms), &[
    S("---Todo de una vez---"),
    D(M::VehicleCustoms, "Max Upgrade & Repair*"),
    D(M::VehicleCustoms, "Max Performance Only"),
    D(M::VehicleLscMods, "1-Click Max Out*"),
    D(M::VehicleCustoms, "Randomize Current Vehicle*"),
    D(M::VehicleLscMods, "Reset Vehicle to Stock"),
    S("---Por partes---"),
    Ir("Piezas", M::VehicleLscMods, "Alerones, parachoques, escapes, motor, vinilos y más."),
    Ir("Pintura", p(Pag::Pintura), "Color principal, secundario, perlado y vinilos."),
    Ir("Colores rápidos", p(Pag::ColoresRapidos), "Colores ya preparados para pintura y neón."),
    Ir("Luces y neón", p(Pag::Neon), "Faros, tubos de neón y su color."),
    Ir("Ruedas", p(Pag::Ruedas), "Antibalas, derrape, agarre y compuesto."),
    Ir("Matrícula, cristales y acabado", p(Pag::Acabado), "Texto de matrícula, tintado, suciedad y transparencia."),
    Ir("Puertas, capó y maletero", M::VehicleDoors, "Abre, cierra o arranca cada puerta."),
    Ir("Extras del modelo", M::VehicleExtras, "Activa o desactiva los extras 1 a 13."),
    S("---Kits---"),
    D(M::VehicleTechSystems, "Turbo Tuning"),
    D(M::VehicleTechSystems, "Nitrous System"),
    D(M::VehicleTechSystems, "Hydraulics Kit"),
    D(M::VehicleTechSystems, "Subwoofer System"),
    D(M::VehicleTechSystems, "Xenon Headlights"),
    D(M::VehicleTechSystems, "Fire Retardant"),
    S("---Avanzado---"),
    Ir("Ajuste por números", M::VehicleTuningIds, "Para quien quiera tocar los identificadores a mano."),
]);

static PINTURA: DefPagina = def("es_pintura", "Pintura", None, &[
    S("---Colores de fábrica---"),
    D(M::VehicleCustoms, "Primary Paint*"),
    D(M::VehicleCustoms, "Secondary Paint*"),
    D(M::VehicleCustoms, "Pearlescent*"),
    D(M::VehicleCustoms, "Wheel & Trim*"),
    D(M::VehicleCustoms, "Paint Gloss*"),
    D(M::VehicleCustoms, "Body Livery*"),
    D(M::VehicleCustoms, "Rainbow Paint Mode"),
    S("---Color principal a medida---"),
    D(M::VehicleCustoms, "Custom Primary Red"),
    D(M::VehicleCustoms, "Custom Primary Green"),
    D(M::VehicleCustoms, "Custom Primary Blue"),
    S("---Color secundario a medida---"),
    D(M::VehicleCustoms, "Custom Secondary Red"),
    D(M::VehicleCustoms, "Custom Secondary Green"),
    D(M::VehicleCustoms, "Custom Secondary Blue"),
    S("---Atajo---"),
    Ir("Colores rápidos", p(Pag::ColoresRapidos), "Colores ya preparados para pintura y neón."),
]);

static COLORES_RAPIDOS: DefPagina = def("es_colores_rapidos", "Colores rápidos", None, &[
    Sec(M::VehicleCustoms, "---Primary RGB"),
    Sec(M::VehicleCustoms, "---Secondary RGB"),
    Sec(M::VehicleCustoms, "---Quick Paint"),
]);

static NEON: DefPagina = def("es_neon", "Luces y neón", None, &[
    Sec(M::VehicleCustoms, "---Lights & Underglow"),
]);

static RUEDAS: DefPagina = def("es_ruedas", "Ruedas", None, &[
    Sec(M::VehicleCustoms, "---Wheels & Tires"),
    D(M::VehicleTechSystems, "Sticky Tires"),
]);

static ACABADO: DefPagina = def("es_acabado", "Matrícula, cristales y acabado", Some(M::VehicleCustoms), &[
    S("---Matrícula---"),
    D(M::VehicleCustoms, "License Plate Text*"),
    D(M::VehicleCustoms, "Randomize License Plate"),
    S("---Cristales---"),
    D(M::VehicleCustoms, "Window Tint Level"),
    D(M::VehicleCustoms, "Window Tint Opacity*"),
    S("---Acabado---"),
    D(M::VehicleCustoms, "Dirt / Mud Level"),
    D(M::VehicleCustoms, "Vehicle Opacity*"),
    D(M::VehiclePhysics, "Invisible Vehicle"),
    D(M::VehicleTechSystems, "Super Wash"),
]);

static RENDIMIENTO: DefPagina = def("es_rendimiento", "Potencia y conducción", None, &[
    S("---Potencia y velocidad---"),
    D(M::VehiclePhysics, "Engine Power"),
    D(M::VehiclePhysics, "Max Speed"),
    D(M::VehiclePhysics, "Infinite Nitro"),
    S("---Agarre y suspensión---"),
    D(M::VehiclePhysics, "Tire Grip"),
    D(M::VehiclePhysics, "Drift Tires"),
    D(M::VehiclePhysics, "Bulletproof Tires"),
    D(M::VehiclePhysics, "Stance / Slam"),
    D(M::VehiclePhysics, "Hydraulics"),
    D(M::VehiclePhysics, "Heavy Vehicle*"),
    D(M::VehicleTuningIds, "Vehicle Downforce*"),
    D(M::VehicleCustoms, "Handling / Driving Style"),
    S("---Frenos---"),
    D(M::VehicleTechSystems, "Super Brake*"),
    D(M::VehicleTechSystems, "Instant Full Stop"),
    S("---Automático---"),
    D(M::VehiclePhysics, "Auto-Repair"),
    D(M::VehiclePhysics, "Auto-Flip"),
    D(M::VehiclePhysics, "Freeze Vehicle"),
]);

static LUCES_MOTOR: DefPagina = def("es_luces_motor", "Luces, gasolina y motor", Some(M::VehicleTechSystems), &[
    S("---Gasolina---"),
    D(M::VehicleTechSystems, "Fuel Tank"),
    D(M::VehicleTechSystems, "Refill Fuel*"),
    D(M::VehicleTechSystems, "Infinite Fuel"),
    D(M::VehicleTechSystems, "Fuel Burn Rate"),
    Sec(M::VehicleTechSystems, "---Headlights, Siren"),
    S("---Motor y radio---"),
    D(M::VehicleOwnership, "Toggle Engine"),
    D(M::VehicleOwnership, "Engine Power"),
    D(M::VehicleOwnership, "Engine Health"),
    D(M::SurvivalCores, "Keep Engine On"),
    D(M::VehicleOwnership, "Mute Radio"),
]);

static ACCESO: DefPagina = def("es_acceso", "Abrir, robar y registrar", Some(M::VehicleOwnership), &[
    S("---Subirte a uno---"),
    D(M::VehicleOwnership, "Warp to Last Car"),
    D(M::VehicleOwnership, "Steal Nearest Car"),
    D(M::VehicleOwnership, "Enter RV Interior"),
    S("---Cerraduras---"),
    D(M::VehicleOwnership, "Unlock All Cars"),
    D(M::VehicleOwnership, "Hotwire Nearest Car"),
    D(M::VehicleOwnership, "Grant Key Cloner"),
    D(M::VehicleOwnership, "Lock / Unlock Car"),
    Sec(M::VehicleOwnership, "---Trackers"),
]);

// ============================================================================
// ARMAS
// ============================================================================

static ARMAS: DefPagina = def("es_armas", "Armas", Some(M::WeaponOptions), &[
    S("---Lo más usado---"),
    D(M::WeaponOptions, "Balanced Loadout"),
    D(M::WeaponOptions, "Refill All Ammo"),
    D(M::WeaponOptions, "Infinite Ammo"),
    D(M::WeaponOptions, "No Reload"),
    D(M::WeaponOptions, "No Recoil"),
    S("---Apartados---"),
    Ir("Todas las armas", M::WeaponBrowser, "Busca cualquier arma y equípala con un clic."),
    Ir("Equipos preparados", M::WeaponLoadouts, "Equipos temáticos, los tuyos guardados y el maletero."),
    D(M::WeaponOptions, "Attachments & Wear*"),
    Ir("Daño y tipo de munición", p(Pag::Disparo), "Fuego rápido, daño, balas explosivas y armas especiales."),
    Ir("Puntería y normas", p(Pag::Reglas), "Mira, interiores, disparar desde el coche y tiendas."),
    Sec(M::WeaponCombatMod, "---Inventory Cleanup"),
]);

static DISPARO: DefPagina = def("es_disparo", "Daño y tipo de munición", None, &[
    S("---Daño---"),
    D(M::WeaponOptions, "One-Hit Kill"),
    D(M::WeaponOptions, "Damage Multiplier"),
    D(M::SurvivalCores, "One-Shot Enemies"),
    S("---Cadencia y recarga---"),
    D(M::WeaponOptions, "Rapid Fire"),
    D(M::WeaponCombatMod, "Rapid Fire Speed"),
    D(M::WeaponCombatMod, "Fast Reloads"),
    D(M::WeaponCombatMod, "Rapid-Fire Trigger"),
    D(M::WeaponCombatMod, "Rapid-Fire Rate"),
    S("---Munición especial---"),
    D(M::WeaponCombatMod, "Explosive Ammo"),
    D(M::WeaponCombatMod, "Fire Ammo"),
    D(M::WeaponCombatMod, "Tranquilizer Rounds"),
    S("---Armas especiales---"),
    D(M::WeaponCombatMod, "Teleport Gun"),
    D(M::WeaponCombatMod, "Delete Gun"),
    Ir("Armas locas", M::WeaponFunMods, "Pistola de gravedad, lanzacoches y 22 armas más."),
]);

static REGLAS: DefPagina = def("es_reglas", "Puntería y normas", None, &[
    S("---Puntería---"),
    D(M::WeaponCombatMod, "Soft-Lock Aimbot"),
    D(M::WeaponCombatMod, "Custom Reticle"),
    S("---Dónde y cómo puedes disparar---"),
    D(M::WeaponOptions, "Weapons in Interiors"),
    D(M::WeaponCombatMod, "All-Weapons Drive-By"),
    D(M::WeaponCombatMod, "Prevent Shop*"),
    D(M::WeaponCombatMod, "Hurt Protected NPCs"),
    S("---Llevar el arma---"),
    D(M::SurvivalCores, "No Auto-Holster"),
    D(M::WeaponCombatMod, "Hide Long Arms on Back"),
    S("---Violencia---"),
    D(M::WeaponCombatMod, "Multi-Dismemberment"),
    D(M::WeaponCombatMod, "Dismemberment Mode"),
]);

// ============================================================================
// NPC
// ============================================================================

static NPC: DefPagina = def("es_npc", "Gente y guardaespaldas", Some(M::PedSpawner), &[
    Ir("Guardaespaldas", p(Pag::Guardaespaldas), "Crea tu escolta, ármala y dale órdenes."),
    Ir("La persona más cercana", p(Pag::NpcCercano), "Reclutar, esposar, cargar, copiar o convertirte en ella."),
    Ir("Crear personas y animales", p(Pag::CatalogoNpc), "Busca a cualquiera del juego y hazlo aparecer."),
    Ir("Dar o quitar armas a la gente", M::NpcWeaponAssign, "Arma o desarma a quien tengas alrededor."),
    Ir("Cantidad de gente y tráfico", p(Pag::Trafico), "Calles vacías, normales o a reventar."),
    S("---Rápido---"),
    D(M::PedSpawner, "Summon Armed Bodyguard"),
    D(M::PedSpawner, "Summon Pet Companion"),
    D(M::PedSpawner, "Dismiss All Defenders"),
]);

static GUARDAESPALDAS: DefPagina = def("es_guardaespaldas", "Guardaespaldas", Some(M::PedSpawner), &[
    S("---Llamarlos---"),
    D(M::PedSpawner, "Summon Armed Bodyguard"),
    D(M::PedSpawner, "Spawn Bodyguard Escort Car"),
    D(M::PedSpawner, "Recruit Closest NPC*"),
    D(M::PedSpawner, "Active Defenders"),
    Sec(M::PedSpawner, "---Squad Orders"),
    S("---Cómo son---"),
    D(M::PedSpawner, "Squad Firearm"),
    D(M::PedSpawner, "Defender Invincibility"),
    D(M::PedSpawner, "Bodyguards Follow Player"),
    D(M::PedSpawner, "Bodyguard Accuracy"),
    D(M::PedSpawner, "Bodyguard Engagement Range"),
    D(M::PedSpawner, "Bodyguard Car Sidearm"),
]);

static NPC_CERCANO: DefPagina = def("es_npc_cercano", "La persona más cercana", Some(M::PedSpawner), &[
    Sec(M::PedSpawner, "---Nearest NPC"),
    Sec(M::PlayerAnimations, "---Tactical Ped"),
    S("---Ropa de los demás---"),
    D(M::WorldPopulation, "Strip Nearby NPCs"),
    D(M::WorldPopulation, "Auto-Strip NPCs"),
    D(M::WorldPopulation, "Strip NPCs Gender Filter"),
]);

static CATALOGO_NPC: DefPagina = def("es_catalogo_npc", "Crear personas y animales", Some(M::PedSpawner), &[
    D(M::PedSpawner, "names.json Missing"),
    S("---Cómo aparecen---"),
    D(M::PedSpawner, "Spawn Role"),
    D(M::PedSpawner, "Squad Firearm"),
    Fin(M::PedSpawner, "---Ped Model Catalog"),
]);

// ============================================================================
// TELETRANSPORTE Y MUNDO
// ============================================================================

static TELETRANSPORTE: DefPagina = def("es_teletransporte", "Teletransporte", Some(M::TeleportOptions), &[
    S("---Al marcador del mapa---"),
    D(M::TeleportOptions, "Teleport To Waypoint*"),
    D(M::TeleportOptions, "Auto-Teleport To Waypoint"),
    D(M::TeleportOptions, "Waypoint Manager*"),
    S("---A un sitio---"),
    D(M::TeleportOptions, "World Landmarks*"),
    D(M::TeleportOptions, "Saved Spots*"),
    D(M::TeleportOptions, "Legacy Favourites"),
    D(M::TeleportOptions, "Nearest Map POI"),
    S("---Aquí cerca---"),
    D(M::TeleportOptions, "Forward*"),
    D(M::TeleportOptions, "Into Nearest Car"),
    D(M::PedSpawner, "Board Nearest Train"),
    S("---Coordenadas---"),
    D(M::TeleportOptions, "Custom Coordinates"),
    D(M::TeleportOptions, "Display Coords"),
]);

static MUNDO: DefPagina = def("es_mundo", "Mundo", None, &[
    S("---Ambiente---"),
    Ir("Hora", p(Pag::Hora), "Cambia, para o acelera el reloj del juego."),
    Ir("Clima", p(Pag::Clima), "Sol, lluvia, nieve, viento y cambios automáticos."),
    Ir("Cielo e iluminación", p(Pag::Cielo), "Color del cielo, ambientes y luz."),
    Ir("Cámara lenta y rápida", p(Pag::Velocidad), "Velocidad del juego y tiempo bala."),
    Ir("Nivel del mar", M::WaterSeaLevel, "Inunda la ciudad o vacía el océano."),
    S("---La ciudad---"),
    Ir("Gente y tráfico", p(Pag::Trafico), "Calles vacías, normales o a reventar."),
    D(M::WorldOptions, "Cleanup"),
    D(M::WorldOptions, "Freeze World"),
    D(M::WorldOptions, "Unlock Nearby Doors"),
    D(M::WorldOptions, "Auto-Unlock Doors"),
    S("---Mapa, misiones y creación---"),
    D(M::WorldOptions, "Reveal Full Map"),
    D(M::WorldOptions, "Reset Map Fog"),
    D(M::WorldOptions, "Missions*"),
    Ir("Editor de objetos", M::ObjectSpooner, "Coloca objetos, coches y gente, y guarda tus mapas."),
]);

static CLIMA: DefPagina = def("es_clima", "Clima", Some(M::WeatherLighting), &[
    Sec(M::WeatherLighting, "---Weather Controls"),
    Sec(M::WeatherLighting, "---Ground Snow"),
    D(M::WeatherLighting, "Rescan Weathers*"),
    Sec(M::WeatherLighting, "---Weather Presets"),
]);

static CIELO: DefPagina = def("es_cielo", "Cielo e iluminación", Some(M::WeatherLighting), &[
    Sec(M::WeatherLighting, "---Mood Presets"),
    S("---Color del cielo---"),
    D(M::WeatherLighting, "Custom Sky Color*"),
    D(M::WeatherLighting, "Sky Color Preset"),
    D(M::WeatherLighting, "Sky Red*"),
    D(M::WeatherLighting, "Sky Green*"),
    D(M::WeatherLighting, "Sky Blue*"),
    D(M::WeatherLighting, "Randomize Sky Color"),
    Sec(M::WeatherLighting, "---Ambient GI"),
]);

static HORA: DefPagina = def("es_hora", "Hora", Some(M::TimeOptions), &[
    Sec(M::TimeOptions, "---Quick Time"),
    Sec(M::TimeOptions, "---World Clock"),
    Sec(M::TimeOptions, "---Clock HUD"),
]);

static VELOCIDAD: DefPagina = def("es_velocidad", "Cámara lenta y rápida", None, &[
    Sec(M::TimeOptions, "---Time Scale"),
    Sec(M::TimeOptions, "---Game Speed"),
]);

static TRAFICO: DefPagina = def("es_trafico", "Gente y tráfico", None, &[
    S("---Gente---"),
    D(M::WorldPopulation, "Ghost Town*"),
    D(M::WorldPopulation, "Ped Density"),
    D(M::WorldPopulation, "Low Ped Density*"),
    D(M::WorldPopulation, "NPC Health"),
    Sec(M::WorldPopulation, "---Street Traffic"),
]);

static DIVERSION: DefPagina = def("es_diversion", "Diversión", Some(M::ChaosRandomizer), &[
    S("---Tú---"),
    Ir("Superpoderes", M::PlayerSuperpowers, "Telequinesis, aliento de fuego, golpe Hulk y más."),
    Ir("Armas locas", M::WeaponFunMods, "Pistola de gravedad, lanzacoches y 22 armas más."),
    S("---El mundo---"),
    Ir("Caos en la ciudad", M::WorldChaos, "Meteoritos, gravedad, explosiones y disturbios."),
    Ir("Modo aleatorio", M::Rainbomizer, "Coches, gente, colores y eventos al azar."),
    S("---Modos de juego---"),
    Ir("Apocalipsis zombi", M::ZombieApocalypse, "La gente se vuelve zombi y te persigue."),
    Ir("Arena por oleadas", p(Pag::Arena), "Aguanta oleadas de enemigos o monta un tiroteo."),
]);

static ARENA: DefPagina = def("es_arena", "Arena por oleadas", Some(M::PedSpawner), &[
    S("---Oleadas---"),
    D(M::PedSpawner, "Wave Survival Status"),
    D(M::PedSpawner, "Start Wave*"),
    D(M::PedSpawner, "Restart Wave*"),
    D(M::PedSpawner, "Escalate*"),
    D(M::PedSpawner, "Stop*"),
    S("---Tiroteos---"),
    D(M::PedSpawner, "Spawn 3v3*"),
    D(M::PedSpawner, "Summon Armed Attacking*"),
    D(M::PedSpawner, "Active Attackers"),
    D(M::PedSpawner, "Dismiss All Attackers"),
]);

// ============================================================================
// CAMARA Y AJUSTES
// ============================================================================

static CAMARA: DefPagina = def("es_camara", "Cámara y pantalla", None, &[
    S("---Vista---"),
    D(M::CameraVisuals, "First-Person"),
    Ir("Tercera persona", p(Pag::TerceraPersona), "Acerca, aleja o desplaza la cámara normal."),
    D(M::CameraVisuals, "Force Third Person*"),
    S("---Fotos y vídeos---"),
    D(M::CameraVisuals, "Photo Mode"),
    D(M::CameraVisuals, "FreeCam"),
    D(M::CameraVisuals, "Dolly Cam"),
    Ir("Ambientes de cine", M::StudioPresets, "Hora dorada, neón de 1986 y otros montajes rápidos."),
    S("---Pantalla---"),
    D(M::CameraVisuals, "HUD"),
    D(M::CameraVisuals, "Visual Filters"),
    Ir("Gráficos", p(Pag::Graficos), "Viñeta, desenfoque, destellos y distancia de dibujado."),
    D(M::CameraVisuals, "Mouse & Aim"),
]);

static TERCERA_PERSONA: DefPagina = def("es_tercera_persona", "Tercera persona", None, &[
    Sec(M::CameraVisuals, "---Custom 3rd-Person"),
]);

static GRAFICOS: DefPagina = def("es_graficos", "Gráficos", None, &[
    S("---Quitar efectos---"),
    D(M::CameraVisuals, "Disable Vignette"),
    D(M::CameraVisuals, "Disable DoF"),
    D(M::CameraVisuals, "Disable Lens Flare"),
    D(M::CameraVisuals, "Disable AFK Camera"),
    D(M::PlayerMovement, "No Slow-Mo Cams"),
    S("---Visión---"),
    D(M::VisionHax, "Night Vision"),
    D(M::VisionHax, "Thermal Vision"),
    Sec(M::WorldPopulation, "---Draw Distance"),
]);

static AJUSTES: DefPagina = def("es_ajustes", "Ajustes", None, &[
    S("---Menú---"),
    Ir("Aspecto del menú", p(Pag::AjustesMenu), "Temas, colores, letra, posición y tamaño."),
    D(M::Settings, "Sound"),
    D(M::Settings, "Remember Last Page"),
    S("---Uso---"),
    D(M::Settings, "Controls"),
    D(M::Settings, "Persistent & Startup"),
    Ir("Plugins y scripts", M::PluginsAndScripts, "Añadidos en .dll y macros .ms."),
    S("---Trucos---"),
    D(M::Settings, "Pause All Cheats"),
    D(M::Settings, "Reset All (Vanilla)"),
    S("---Configuración---"),
    D(M::Settings, "Save Config"),
    D(M::Settings, "Reset Config"),
    D(M::Settings, "Clear Favourites"),
    D(M::Settings, "About"),
    D(M::Settings, "Developer Tools"),
]);

static AJUSTES_MENU: DefPagina = def("es_ajustes_menu", "Aspecto del menú", None, &[
    D(M::Settings, "UI Style"),
    D(M::Settings, "Themes"),
    D(M::Settings, "Display & 4K"),
    D(M::SettingsAppearance, "Menu Colours"),
    D(M::SettingsAppearance, "Menu Fonts"),
    D(M::SettingsAppearance, "Menu Header Banner"),
    D(M::SettingsAppearance, "Menu Position"),
    S("---Detalles---"),
    D(M::SettingsAppearance, "Gradients"),
    D(M::SettingsAppearance, "Titlebox Globe"),
    D(M::SettingsAppearance, "Thin Line*"),
    D(M::SettingsAppearance, "Centre Title"),
    D(M::SettingsAppearance, "Centre Options"),
    D(M::SettingsAppearance, "Centre Breaks"),
    D(M::SettingsAppearance, "Shop Header Banners"),
    D(M::SettingsAppearance, "Show Item Preview*"),
    D(M::SettingsAppearance, "Show Description Bar"),
    D(M::SettingsAppearance, "Sync Menyoo*"),
]);

// ============================================================================
// Montaje de las paginas
// ============================================================================

fn coincide(etiqueta: &str, patron: &str) -> bool {
    match patron.strip_suffix('*') {
        Some(ini) => etiqueta.starts_with(ini),
        None => etiqueta == patron,
    }
}

/// Construye cada pagina de origen una sola vez por montaje.
struct Origenes<'a> {
    estado: &'a MenyooState,
    hechos: Vec<(SubmenuId, Vec<MenuItem>)>,
}

impl Origenes<'_> {
    fn de(&mut self, sub: SubmenuId) -> &[MenuItem] {
        let i = match self.hechos.iter().position(|(s, _)| *s == sub) {
            Some(i) => i,
            None => {
                self.hechos.push((sub, self.estado.build_items_for(sub)));
                self.hechos.len() - 1
            }
        };
        &self.hechos[i].1
    }
}

impl MenyooState {
    /// Entradas del menu principal: 14 filas, todas visibles sin desplazarse.
    pub(super) fn filas_principales() -> [(&'static str, SubmenuId, &'static str); 12] {
        [
            ("Desbloqueos", p(Pag::Desbloqueos), "Todo lo que se puede desbloquear, junto: banco, mapa, armas, coches y habilidades."),
            ("Jugador", p(Pag::Jugador), "Salud, policía, movimiento, habilidades, inventario y animaciones."),
            ("Apariencia", p(Pag::Apariencia), "Personaje, ropa, cuerpo, tatuajes y bolsas."),
            ("Dinero", p(Pag::Dinero), "Saldos, añadir o quitar dinero, límites y banco."),
            ("Vehículos", p(Pag::Vehiculos), "Generar, guardar, tunear, conducir y abrir coches."),
            ("Armas", p(Pag::Armas), "Conseguir armas, munición, accesorios, daño y puntería."),
            ("Gente y guardaespaldas", p(Pag::Npc), "Tu escolta, transeúntes, mascotas y tráfico."),
            ("Teletransporte", p(Pag::Teletransporte), "Ve al marcador, a sitios famosos o a los tuyos guardados."),
            ("Mundo", p(Pag::Mundo), "Hora, clima, tráfico, mapa, misiones y editor de objetos."),
            ("Diversión", p(Pag::Diversion), "Superpoderes, armas locas, zombis, caos y modo aleatorio."),
            ("Cámara y pantalla", p(Pag::Camara), "Primera persona, cámara libre, fotos, filtros y HUD."),
            ("Ajustes", p(Pag::Ajustes), "Aspecto del menú, teclas, sonido, inicio y plugins."),
        ]
    }

    pub(super) fn montar_pagina(&self, pag: Pag) -> Vec<MenuItem> {
        let filas = pag.def().filas;
        let mut org = Origenes { estado: self, hechos: Vec::new() };
        let mut out: Vec<MenuItem> = Vec::with_capacity(filas.len() + 8);
        for fila in filas {
            match *fila {
                S(t) => out.push(MenuItem::sep(t)),
                Ir(l, sub, d) => out.push(MenuItem::submenu(l, sub, d, true)),
                Acc(l, a, d) => {
                    out.push(match a {
                        Action::ToggleSuperJump => {
                            MenuItem::toggle(l, self.player_super_jump, a, d, true)
                        }
                        _ => MenuItem::option(l, a, d, true),
                    });
                }
                D(sub, patron) => {
                    out.extend(org.de(sub).iter().find(|it| !it.is_break && coincide(&it.label, patron)).cloned());
                }
                N(sub, patron, nombre, ayuda) => {
                    if let Some(it) = org.de(sub).iter().find(|it| !it.is_break && coincide(&it.label, patron)) {
                        let mut it = it.clone();
                        it.label = nombre.to_owned();
                        it.description = ayuda.to_owned();
                        out.push(it);
                    }
                }
                Sec(sub, titulo) | Fin(sub, titulo) => {
                    let hasta_el_final = matches!(fila, Fin(..));
                    let origen = org.de(sub);
                    if let Some(ini) = origen.iter().position(|it| it.is_break && it.label.starts_with(titulo)) {
                        out.push(origen[ini].clone());
                        out.extend(
                            origen[ini + 1..]
                                .iter()
                                .take_while(|it| hasta_el_final || !it.is_break)
                                .cloned(),
                        );
                    }
                }
            }
        }
        // Un separador sin nada debajo (opciones que esta version del juego no ofrece) no pinta nada.
        let mut i = 0;
        while i < out.len() {
            if out[i].is_break && out.get(i + 1).is_none_or(|sig| sig.is_break) {
                out.remove(i);
            } else {
                i += 1;
            }
        }
        out
    }

    /// Todas las paginas a las que se llega desde el menu principal (para el buscador).
    pub(super) fn paginas_alcanzables(&self) -> Vec<SubmenuId> {
        let mut vistas = vec![SubmenuId::MainMenu];
        let mut i = 0;
        while i < vistas.len() {
            for it in self.build_items_for(vistas[i]) {
                if let Action::OpenSub(sub) = it.action
                    && !vistas.contains(&sub)
                    && !matches!(
                        sub,
                        SubmenuId::Favourites
                            | SubmenuId::PluginCustom(_)
                    )
                {
                    vistas.push(sub);
                }
            }
            i += 1;
        }
        vistas.remove(0);
        vistas
    }

    /// Pasos de "Desbloquear todo". Lo que ya esta activado no se vuelve a tocar.
    /// El gimnasio se deja fuera a proposito porque cambia el fisico del personaje.
    pub(super) fn preparar_desbloqueo_total(&mut self) -> usize {
        let pasos = [
            (true, Action::UnlockBankAndWorkshops),
            (!(self.unlock_cash_caps || hook::cash_caps_unlocked()), Action::ToggleUnlockCashCaps),
            (!self.cfg.reveal_full_map, Action::ToggleRevealFullMap),
            (true, Action::MaxAllRpgAttributes),
            (true, Action::MaxAllPlayerStats),
            (true, Action::GiveInventoryToolsKit),
            (true, Action::GrantPedKeyCloner),
            (!self.disable_clone_key, Action::ToggleDisableCloneKey),
            (true, Action::UnlockAllTrunkWeapons),
            (!self.wep_anywhere, Action::ToggleWeaponsAnywhere),
            (!self.auto_unlock_doors, Action::ToggleAutoUnlockDoors),
        ];
        self.desbloqueo_pasos = pasos.into_iter().filter(|(hace, _)| *hace).map(|(_, a)| a).collect();
        self.desbloqueo_total = self.desbloqueo_pasos.len();
        self.desbloqueo_ultimo = None;
        self.desbloqueo_total
    }

    /// Lanza un paso pendiente cada 400 ms para no meter todo en el mismo fotograma.
    pub(super) fn avanzar_desbloqueo_total(&mut self, ahora: Instant) {
        if self.desbloqueo_pasos.is_empty()
            || self
                .desbloqueo_ultimo
                .is_some_and(|t| ahora.saturating_duration_since(t) < Duration::from_millis(400))
        {
            return;
        }
        self.desbloqueo_ultimo = Some(ahora);
        if let Some(accion) = self.desbloqueo_pasos.pop_front() {
            self.execute(accion, 0);
            let hechos = self.desbloqueo_total - self.desbloqueo_pasos.len();
            self.toasts.clear();
            let fin = self.desbloqueo_pasos.is_empty();
            self.push_toast(
                "Desbloqueos",
                &format!("{hechos} de {}", self.desbloqueo_total),
                if fin {
                    "Listo. Guarda la partida en el juego para conservarlo."
                } else {
                    "Desbloqueando, un momento..."
                },
                Duration::from_secs(if fin { 6 } else { 4 }),
                fin,
            );
        }
        self.dirty = true;
    }
}
