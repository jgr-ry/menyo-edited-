# Menyoo en español

Menú de trucos para el **modo historia**, sin conexión. Es una versión de [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) reordenada, entera en español y sin ninguna función online.

![Menú principal, Desbloqueos y sus armas](docs/capturas/desbloqueos.png)

## Instalar

1. Baja [Menyoo-ES-v1.0.0.zip](https://github.com/jgr-ry/menyo-edited-/raw/main/descargas/Menyoo-ES-v1.0.0.zip) y extráelo entero.
2. Cierra el juego y abre `Instalar.cmd`.
3. Pulsa **1** y elige la carpeta del programa con el que abres el juego (no la que tiene los archivos `.rpf`).
4. Abre el juego y pulsa **F7**, o **RB + cruceta abajo** con el mando.

La primera vez, el instalador pide permiso para bajar el Menyoo oficial. Hace falta por el [mapa del juego](#el-mapa-del-juego).

### Con Tequila

Está hecho para [Tequila](https://github.com/recompdev/tequila), en su versión clásica y en la nativa, y sale en su pestaña **Mods**. Hay dos formas de ponerlo:

- **Con el instalador:** elige la carpeta de `tequila.exe`. Lo deja todo listo.
- **Desde la pestaña Mods:** arrastra [Menyoo-ES-v1.0.0-Tequila.zip](https://github.com/jgr-ry/menyo-edited-/raw/main/descargas/Menyoo-ES-v1.0.0-Tequila.zip). Después baja a Descargas el [ZIP oficial de Menyoo](https://github.com/joeplenty/menyoo-dx12/releases/latest), pulsa **Obtener el mapa del juego** en el menú y reinicia el juego. Así también se cambian los ajustes desde el lanzador.

Qué tiene de específico:

- **F7** abre el menú y **F2** va al destino marcado. Un perfil de compatibilidad reserva esas teclas, para que F7 no cambie además a primera persona.
- El mando se lee por el mismo `GameInput` que Tequila da al juego, así que sirve cualquiera que Tequila reconozca, también DualSense y DualShock 4.
- Con el menú abierto, el juego no recibe el mando.

Haz una copia de tu partida antes de usar los desbloqueos: quedan guardados en ella.

## Qué hay en Desbloqueos

**Desbloquear todo** lanza de una vez el banco, los talleres, los límites, el mapa, los atributos, las armas, los coches, las puertas y las herramientas. No toca el gimnasio, porque cambia el físico del personaje.

| Sección | Para qué sirve |
| --- | --- |
| Habilidades y progreso | Atributos, gimnasio y barras |
| Ropa, peinados y tatuajes | Prendas, conjuntos, peinados y tatuajes |
| Personajes y animales | Jugar con cualquier persona o animal |
| Reputación e historial | Karma, relación de pareja, delitos y recompensas |
| Banco, talleres y límites | Cuenta, talleres y topes de dinero |
| Armas y accesorios | Armas, accesorios y zonas donde usarlas |
| Objetos y herramientas | Herramientas de atraco, botiquines y bolsas |
| Coches cerrados y propiedad | Abrir cualquier coche y quedártelo |
| Mejoras y piezas del taller | Todas las mejoras, también las ocultas |
| Mapa y lugares | Mapa sin niebla y todos los sitios |
| Puertas e interiores | Abrir puertas y entrar en interiores |
| Misiones | Lanzar cualquier misión del catálogo |

## El resto del menú

![Jugador, Vehículos y Mundo](docs/capturas/menus.png)

Jugador, Apariencia, Dinero, Vehículos, Armas, Gente y guardaespaldas, Teletransporte, Mundo, Diversión, Cámara y pantalla, y Ajustes. **Ctrl + F** busca cualquier opción por su nombre.

## El mapa del juego

Los trucos necesitan saber en qué dirección de memoria está cada cosa. El código público de Menyoo no incluye esos datos: solo van dentro de la descarga oficial de su autor. Este repositorio tampoco los incluye.

El instalador baja esa descarga oficial, la abre unos segundos en tu PC y le pide las direcciones con una función pública de su kit de plugins (`lookup_rva`). El resultado se guarda en `menyooStuff\rvas.json`.

Si el juego se actualiza y los trucos dejan de ir, espera a que salga un Menyoo oficial nuevo y usa la opción **2** del instalador.

## Limitaciones

- La 1.0.0 está probada con pruebas automáticas y con el código de Tequila 1.0.0, pero todavía no dentro del juego.
- Los nombres del catálogo del juego (coches, ropa, misiones) salen como en el Menyoo oficial, casi siempre en inglés.
- Las DLL no llevan firma digital, así que el antivirus puede avisar. Si lo prefieres, compílalas tú.
- El mapa vale para la versión del juego que soporte el Menyoo oficial descargado.

## Compilar

Con [Rust](https://rustup.rs) 1.88 o posterior. En Windows, desde Git Bash:

```bash
OBJETIVO=x86_64-pc-windows-msvc bash instalador/empaquetar.sh
```

En Linux, con [llvm-mingw](https://github.com/mstorsjo/llvm-mingw/releases):

```bash
rustup target add x86_64-pc-windows-gnullvm
LLVM_MINGW=/ruta/a/llvm-mingw bash instalador/empaquetar.sh
```

Los dos ZIP quedan en `dist/`.

| Carpeta | Contenido |
| --- | --- |
| `src/menu/organizado.rs` | Todos los apartados del menú: aquí se cambia el orden |
| `config/languages/es-ES.json` | Los textos en español |
| `src/gameinput.rs` | El mando en Tequila y compatibles |
| `proxy/` | La DLL que carga el juego |
| `crates/exportador-mapa/` | El plugin que lee el mapa |
| `src/mapa.rs` | Obtener el mapa desde el propio menú |
| `instalador/` | Instalador, perfil de Tequila y empaquetado |

Para cambiar textos sin compilar, crea `menyooStuff\languages\mis-textos.json`; el formato está en [config/languages/README.txt](config/languages/README.txt).

## Créditos y licencia

El motor es obra de **joeplenty** y quienes colaboran en [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12). Licencia MIT, ver [LICENSE](LICENSE). Este proyecto no está afiliado a su autor ni a Rockstar Games.
