<div align="center">

# GENTLE FORCE: BOROUGH BREAKERS

### Run & gun 2D en pixel art · Rust + WebAssembly · Nueva York grafiteada

[![Jugar ahora](https://img.shields.io/badge/%E2%96%B6_JUGAR_AHORA-GitHub_Pages-ff3d8b?style=for-the-badge)](https://paulortpo.github.io/gentle-force-borough-breakers/)
[![Repo](https://img.shields.io/badge/GitHub-paulortpo%2Fgentle--force-2de2e6?style=for-the-badge&logo=github)](https://github.com/paulortpo/gentle-force-borough-breakers)
[![Rust](https://img.shields.io/badge/Rust-1.100-ffd23f?style=for-the-badge&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![macroquad](https://img.shields.io/badge/macroquad-0.4-9b5cff?style=for-the-badge)](https://macroquad.rs/)
[![Gentleman Game Jam](https://img.shields.io/badge/Gentleman_Game_Jam-2025-ff3d8b?style=for-the-badge)](https://gentlemanprogramming.com/)

**Inspirado en Fighting Force (PS1, 1997) · Hecho para la Gentleman Game Jam de la comunidad de Alan / Gentleman Programming**

</div>

![Tráiler de Gentle Force: Borough Breakers](media/trailer.gif)

> *Tráiler: título → selector de personajes → El Bronx → jefe del Bronx → Laboratorio Subterráneo → El Rey del Sindicato → Victoria.*

---

## 🎮 ¿Qué es?

**Gentle Force: Borough Breakers** es un **run & gun 2D de desplazamiento lateral** con estética **pixel art de 16 bits**, jugable directamente en el navegador (PC y celular) y también compilable como aplicación nativa de escritorio.

El **Sindicato del Asfalto** tomó los cinco distritos de Nueva York: cobra peaje en el Bronx, controla el subway, compró la comisaría y puso su torre en el centro. Tres **capos de la tecnología** —con los colores de Google, Apple y NVIDIA— salen a recuperar la ciudad manzana por manzana… y un cuarto personaje secreto, **EL GENTLEMAN**, se suma si conocés el código Konami.

- 🕹️ **Jugabilidad:** correr, saltar, agacharse, apuntar en 8 direcciones (con sprites propios apuntando arriba), **15 armas**, potenciadores, checkpoints y 3 vidas por partida.
- 🗺️ **10 niveles** con ambientación y mecánica nueva cada uno, cada uno con su **jefe** (el final, de **3 fases**).
- 👥 **Cooperativo local** para 2 jugadores, controles táctiles, pantalla completa, 10 logros, ranking local y secretos.
- 🦀 **Rust + macroquad** compilado a WebAssembly: un solo binario `.wasm` con todo el arte, la música y la lógica; sin dependencias externas en runtime.

### Inspiración y comunidad

- **Fighting Force** (Core Design / Eidos, **PS1, 1997**) es la inspiración declarada: acción urbana, personajes con estilo propio y escenarios callejeros. Acá se toma ese ADN y se lo lleva a un **run & gun 2D** con universo, personajes, sprites, música y escenarios **100 % originales** (no se copió ningún recurso del juego original).
- **Gentleman Game Jam**: competencia de la comunidad de **Alan / Gentleman Programming** ([gentlemanprogramming.com](https://gentlemanprogramming.com/)), con las consignas de `message.txt` (10 niveles, 3 vidas, 5 armas, 3 personajes, 10 jefes, etc.).
- **EL GENTLEMAN** usa el personaje pixel art de *Save Developer Day* y la rosa neón de **gentlemanprogramming.com**, la marca de la comunidad.
- Las **15 armas** son un homenaje a *Call of Duty: Modern Warfare 2* (2009) — SCAR-H, ACR, FAMAS, STRIKER, INTERVENTION, RPG-7, M4A1, UMP45, AK-47, TAR-21, WA2000, BARRETT .50, AA-12 y MINIMI — adaptadas a este juego; el lanzallamas es un guiño al clásico de la saga.

### 📖 La historia (lore)

- **La ciudad:** Nueva York vive de la calle — grafitis, talleres, música y código abierto — hasta que **el Sindicato del Asfalto** empezó a comprar manzanas y cobrar peaje.
- **El Sindicato:** controla el subway, compró la comisaría, llenó el puerto y levantó su torre en el centro. Su jefe, **el Rey del Asfalto**, quiere una ciudad sin calle: sin grafitis, sin vecinos, sin resistencia.
- **La resistencia GENTLE:** el nombre viene de *Los Gentle*, un viejo crew de grafiteros que marcaba las paredes para señalar refugios. Hoy es una red de vecinos, artistas y programadores. Su fundador, **EL GENTLEMAN**, desapareció cuando el Sindicato tomó la torre; dejó su lema: *código limpio, calle limpia*.
- **Las marcas GENTLE (el objetivo real):** el Gentleman escondió **diez marcas GENTLE**, una por barrio, antes de desaparecer: juntas forman el mapa hacia **GENTLE HQ**. En cada nivel hay una escondida (el HUD lleva la cuenta con `MARCA x/10`); al recuperar las 10 se abre el **nivel secreto GENTLE HQ**.
- **Los tres capos:** el Sindicato les cortó las búsquedas, los dispositivos y las gráficas. **EL BUSCADOR**, **EL CORE** y **EL VERDE** salen a recuperarlos… y a romper el asfalto.

La historia se cuenta en **5 láminas ilustradas y animadas** (HISTORIA en el menú principal, o como prólogo antes de arrancar la campaña): la ilustración entra deslizándose con un zoom lento (Ken Burns), el título pulsa y el texto se escribe a máquina letra por letra; con puntos de progreso animados. En la última lámina elegís **cómo te llamamos** (tus iniciales de resistente) y la calle te nombra. Cada nivel tiene su propia introducción y el final tiene epílogo con tu nombre.

---

## 📸 Capturas

| | |
|---|---|
| ![Título](media/screenshots/01_title.png) **Título** — arte clave con los 3 capos | ![Selector](media/screenshots/02_character_select.png) **Selector de personajes** — 4 luchadores con poderes de marca |
| ![Nivel 1](media/screenshots/03_level1_bronx.png) **Nivel 1 · El Bronx** — enemigos y objetos con arte IA | ![Jefe del Bronx](media/screenshots/04_boss_bronx.png) **Jefe · El Matón del Bronx** (sprite IA en juego) |
| ![Nivel 8](media/screenshots/05_level8_lab.png) **Nivel 8 · Laboratorio Subterráneo** | ![Jefe final](media/screenshots/06_boss_kingpin.png) **Jefe final · El Rey del Sindicato** |
| ![Nivel completado](media/screenshots/07_level_clear.png) **Nivel completado** — medalla, rango, estrellas y confeti | ![Victoria](media/screenshots/08_victory.png) **Pantalla de victoria** |
| ![Ranking](media/screenshots/09_ranking.png) **Ranking local** — podio animado | ![Logros](media/screenshots/10_achievements.png) **Logros** — tarjetas con iconos IA |
| ![Cómo jugar](media/screenshots/11_how_to_play.png) **Cómo jugar** — guía ilustrada (5 páginas) | ![Arsenal](media/screenshots/15_help_arsenal.png) **Guía · Arsenal MW2 (15 armas)** |
| ![Héroes](media/screenshots/16_help_heroes.png) **Guía · Personajes** | ![Historia](media/screenshots/12_story.png) **Historia ilustrada y animada** |
| ![Iniciales](media/screenshots/13_story_callsign.png) **Elegí cómo te llamamos** | ![Apuntar arriba](media/screenshots/14_aim_up.png) **Sprites propios al apuntar arriba** |
| ![Niveles](media/screenshots/17_level_select.png) **Selección de nivel** — páginas con vista previa del fondo | ![Créditos](media/screenshots/18_credits.png) **Créditos** — scroll con arte e info |

---|---|
| ![Título](media/screenshots/01_title.png) **Título** — arte clave con los 3 capos | ![Selector](media/screenshots/02_character_select.png) **Selector de personajes** — 4 luchadores con poderes de marca |
| ![Nivel 1](media/screenshots/03_level1_bronx.png) **Nivel 1 · El Bronx** | ![Jefe del Bronx](media/screenshots/04_boss_bronx.png) **Jefe · El Matón del Bronx** |
| ![Nivel 8](media/screenshots/05_level8_lab.png) **Nivel 8 · Laboratorio Subterráneo** | ![Jefe final](media/screenshots/06_boss_kingpin.png) **Jefe final · El Rey del Sindicato** |
| ![Nivel completado](media/screenshots/07_level_clear.png) **Nivel completado** | ![Victoria](media/screenshots/08_victory.png) **Pantalla de victoria** |
| ![Ranking](media/screenshots/09_ranking.png) **Ranking local** | ![Logros](media/screenshots/10_achievements.png) **Logros** |
| ![Cómo jugar](media/screenshots/11_how_to_play.png) **Cómo jugar** | ![Historia](media/screenshots/12_story.png) **Historia ilustrada (lámina 1)** |
| ![Iniciales](media/screenshots/13_story_callsign.png) **Elegí cómo te llamamos** | ![Apuntar arriba](media/screenshots/14_aim_up.png) **Apuntar arriba o en diagonal** |
| ![Fondos IA](art/bg_fortress.png) **Nivel 10 · Torre del Sindicato** (arte IA) | ![Jefe final](art/boss_kingpin.png) **Carta de jefe** (arte IA) |

### Galería de los 10 niveles (fondos con Nano Banana 3)

| | |
|---|---|
| ![El Bronx](art/bg_bronx.png) **1 · El Bronx** | ![Tejados](art/bg_rooftops.png) **2 · Tejados del Barrio** |
| ![Subway](art/bg_subway.png) **3 · Subway Fantasma** | ![Comisaría](art/bg_precinct.png) **4 · Comisaría Blindada** |
| ![Puente](art/bg_bridge.png) **5 · Puente Atascado** | ![Invierno](art/bg_winter.png) **6 · Invierno en la Ciudad** |
| ![Depósito](art/bg_warehouse.png) **7 · Depósito del Puerto** | ![Laboratorio](art/bg_lab.png) **8 · Laboratorio Subterráneo** |
| ![Torre Cero-G](art/bg_tower.png) **9 · Torre Cero-G** | ![Torre del Sindicato](art/bg_fortress.png) **10 · Torre del Sindicato** |

### Galería de jefes (cartas de presentación con Nano Banana 3)

| | |
|---|---|
| ![El Matón del Bronx](art/boss_mook.png) **El Matón del Bronx** | ![El Francotirador](art/boss_sniper.png) **El Francotirador** |
| ![El Tren Fantasma](art/boss_train.png) **El Tren Fantasma** | ![Mechano-Warden](art/boss_mech.png) **Mechano-Warden** |
| ![El Segador del Puente](art/boss_reaper.png) **El Segador del Puente** | ![La Reina del Hielo](art/boss_frost.png) **La Reina del Hielo** |
| ![El Aplastador](art/boss_crusher.png) **El Aplastador** | ![Alfa Mutante](art/boss_mutant.png) **Alfa Mutante** |
| ![Guardián Cero-G](art/boss_warden.png) **Guardián Cero-G** | ![El Rey del Sindicato](art/boss_kingpin.png) **El Rey del Sindicato** |

Cada jefe aparece con su **carta de presentación** al entrar en la arena (arte generado con Nano Banana 3 y reducido a pixel art 512×288).

---

## 📦 Entrega de la jam

| Campo | Detalle |
|---|---|
| **Nombre del videojuego** | Gentle Force: Borough Breakers |
| **Enlace para jugar** | https://paulortpo.github.io/gentle-force-borough-breakers/ |
| **Repositorio de GitHub** | https://github.com/paulortpo/gentle-force-borough-breakers |
| **Tecnologías utilizadas** | **Rust** (edición 2021) + **macroquad 0.4** → **WebAssembly** (`wasm32-unknown-unknown`), bundle JS mínimo de miniquad (`web/mq_js_bundle.js`) con puente propio de `localStorage`, HTML/CSS estático para GitHub Pages. Sin frameworks de UI ni assets externos en runtime. |
| **Herramientas de IA utilizadas** | **Pi + Gentle Shell / Gentle AI (ODD)** como arnés de desarrollo y orquestación; **Nano Banana 3 vía Gemini web** para las ilustraciones (arte clave, 10 fondos de nivel, 4 retratos y 4 sprites en juego). La música chiptune (13 pistas) y los 27 efectos de sonido son **síntesis procedural en Rust** (WAV generados en el arranque). |
| **Tiempo de desarrollo** | Una sesión maratónica de jam (aprox. 3 horas de trabajo asistido). |

---

## ✅ Cumplimiento de consignas (punto por punto)

### 1. Estilo de juego
- **Run & gun 2D lateral** ✔ — cámara con scroll horizontal, 480×270 lógicos escalados con letterbox pixelado.
- **Pixel art 8/16 bits** ✔ — sprites, HUD y fuente bitmap 5×7 procedurales; ilustraciones IA reducidas a 512×288 / 96 colores.
- **Ambientación, personajes y universo originales** ✔ — capos de la tecnología de parodia + barrio del Sindicato del Asfalto; sin recursos de otros juegos.
- **Jugable desde el navegador** ✔ — https://paulortpo.github.io/gentle-force-borough-breakers/ (WebAssembly, sin instalar nada).

### 2. Personajes (mínimo 3)
| Personaje | Empresa (color) | Atributos | Poder de marca | Apariencia |
|---|---|---|---|---|
| **EL BUSCADOR** | Google (azul/rojo/amarillo/verde) | HP 85 · vel. 172 · cadencia 1.15 | **Búsqueda en 4 colores**: la SCAR-H dispara 4 balas de colores en abanico | Campera blanca, camisa azul, anteojos |
| **EL CORE** | Apple (blanco/plata/negro + arcoíris) | HP 120 · vel. 150 · recibe −25% daño | **Ecosistema cerrado**: invulnerabilidad y escudos más largos | Campera plateada, cuello alto negro, pelo gris |
| **EL VERDE** | NVIDIA (verde neón / negro) | HP 100 · vel. 160 · daño 1.1 | **Trazado de rayos**: balas que rebotan 1 vez y +20% daño a jefes | Cuero negro, detalles verde neón |
| **EL GENTLEMAN** 🔒 | Secreto · líder de la resistencia GENTLE (Konami o 10 marcas) | HP 110 · +1 vida inicial | **Clean Code**: potenciadores ×2 | Personaje pixel art de gentlemanprogramming.com |

- **Apariencia, atributos y habilidades diferentes** ✔ · **Animaciones** de movimiento, salto, disparo, daño y muerte ✔ (poses procedurales para los enemigos y el jefe; sprites IA para los jugadores con inclinación, rebote de carrera, agacharse y flash de daño).

### 3. Mecánicas
Correr ✔ · saltar ✔ · agacharse ✔ (y bajar de plataformas con abajo + salto) · **disparar en 8 direcciones** ✔ (arriba, diagonales, abajo en el aire, agachado) · plataformas y obstáculos ✔ (plataformas de un solo sentido, sólidas, móviles, cintas, púas, láseres, ácido, pozos) · sistema de colisiones AABB ✔ · **tres vidas por partida** ✔ · **invulnerabilidad temporal** al recibir daño ✔ (parpadeo) · **checkpoints** ✔ (banderas rosas).

### 4. Armas y potenciadores
| Arma | Categoría | Detalle |
|---|---|---|
| **SCAR-H** | Disparo convencional | Munición infinita; Google dispara 4 balas de colores |
| **ACR** | Asalto rápido | Cadencia alta, 160 balas |
| **FAMAS** | Disparo múltiple | Ráfaga de 3 proyectiles en abanico |
| **STRIKER** | Disparo múltiple | Escopeta automática de 5 perdigones |
| **INTERVENTION** | Láser | Rayo perforante que atraviesa enemigos |
| **LANZALLAMAS** | Lanzallamas | Cono de fuego a corta distancia |
| **RPG-7** | Lanzacohetes | Explosión en área (70 de daño) |
| **M4A1** | Rifle equilibrado | Rápido y preciso, 220 balas |
| **UMP45** | Subfusil rápido | Cadencia muy alta a corta distancia |
| **AK-47** | Pesado y potente | 16 de daño por bala, más lento |
| **TAR-21** | Ráfaga doble | 2 proyectiles por disparo |
| **WA2000** | Francotirador preciso | Balas perforantes de alto daño |
| **BARRETT .50** | Antiblindaje perforante | 60 de daño, atraviesa todo en línea |
| **AA-12** | Escopeta automática | 5 perdigones por disparo, automática |
| **MINIMI** | Ametralladora ligera | 300 balas con dispersión |

Las 15 armas se reparten en las cajas de los niveles (las 8 nuevas aparecen desde el nivel 1) y se muestran con su icono IA en el HUD y en la guía ilustrada.

**Potenciadores** ✔ velocidad (+35% por 10 s), escudo/protección (8 s), vida extra (+1) y botiquín (+40 vida).

### 5. Los 10 niveles (Nueva York, una mecánica nueva por nivel)
| # | Nivel | Ambientación | Desafío / mecánica nueva | Jefe |
|---|---|---|---|---|
| 1 | El Bronx | Calle del Bronx al atardecer, grafitis y bodegas | Introducción y combate básico | El Matón del Bronx |
| 2 | Tejados del Barrio | Azoteas de noche con skyline y luna | Francotiradores en plataformas y pozos entre azoteas | El Francotirador |
| 3 | Subway Fantasma | Estación de subway abandonada | Plataformas móviles sobre las vías | El Tren Fantasma |
| 4 | Comisaría Blindada | Comisaría de noche con neones rojos/azules | Trampas de púas, láseres y torretas | Mechano-Warden |
| 5 | Puente Atascado | Puente colgante al atardecer | Vehículos enemigos (motoqueros) | El Segador del Puente |
| 6 | Invierno en la Ciudad | Calle nevada con luces navideñas | Superficies resbaladizas (hielo) | La Reina del Hielo |
| 7 | Depósito del Puerto | Puerto industrial nocturno | Cintas transportadoras | El Aplastador |
| 8 | Laboratorio Subterráneo | Laboratorio tóxico verde | Enemigos mutantes y charcos de ácido | Alfa Mutante |
| 9 | Torre Cero-G | Antena sobre las nubes | Gravedad reducida | Guardián Cero-G |
| 10 | Torre del Sindicato | Fortaleza roja bajo la tormenta | Combate definitivo | El Rey del Sindicato (3 fases) |
| ★ | **GENTLE HQ** (secreto) | Refugio de la resistencia en la azotea | Nivel oculto: mezcla de enemigos y láseres | Guardián Cero-G |

### 6. Enemigos y jefes
- **10 tipos de enemigos** con comportamientos distintos: matón (melee), fusilero (a distancia), francotirador (estacionario con mira láser), dron (volador), bombardero (granadas en arco), bruto (escudo frontal que bloquea balas), torreta (ráfagas), mutante (saltos), motoquero (vehículo) y kamikaze (explota). ✔ terrestres, voladores y a distancia.
- **Un jefe al final de cada nivel** ✔ · **patrón distinto por jefe** ✔ (carga/salto/ondas, teletransporte entre percheos, embestidas de tren con rayos, ráfagas/misiles/láser bajo-alto, dashes con minas y sierras, lluvia de hielo y abanicos, pistones y sierras rebotantes, saltos con ácido e invocaciones, anillos/orbes/láser/espiral, y el final con **3 fases**: luchador → armadura mecánica → furia flotante). ✔

### 7. Interfaz y experiencia
Pantalla de inicio ✔ · selector de personajes ✔ · instrucciones y controles ✔ · HUD con vidas, arma/munición, puntuación y nivel ✔ · menú de pausa ✔ · pantalla de Game Over ✔ · pantalla de victoria ✔ · ranking local de puntuaciones ✔ (top 10 en `localStorage`).

### 8. Sonido
Música retro ✔ (13 pistas chiptune sintetizadas: una por nivel + tema de título + música de jefes + música del jefe final) · efectos para disparos, explosiones, saltos, daño, pickups, checkpoints, jefes ✔ · música especial para jefes ✔ · silenciar con **M** o el botón SONIDO ✔.

### ⭐ Puntos extra
- **Cooperativo local** ✔ (2 jugadores en el mismo teclado).
- **Compatibilidad con dispositivos móviles** ✔ (controles táctiles en pantalla + canvas responsive).
- **Escenarios destructibles e interacción con objetos** ✔ (cajas que sueltan armas y potenciadores; **barriles rojos** que explotan en cadena y dañan a enemigos y jefes).
- **Secretos** ✔ (una **marca GENTLE** de la resistencia oculta por nivel, personaje secreto, nivel secreto GENTLE HQ).
- **Sistema de logros** ✔ (10 logros con toasts y guardado).
- **Cinemáticas e historia** ✔ (introducción por nivel, textos de historia y final).
- **Código Konami** ✔ — `↑ ↑ ↓ ↓ ← → ← → B A` en el título: desbloquea a **EL GENTLEMAN** y los 10 niveles (+5000 puntos si ya estaba activo).
- **Joystick** ✔ — gamepads vía Web Gamepad API: stick o cruceta para moverse y apuntar, `A` saltar, `X`/`RT` disparar, `Start` pausa; en menús cruceta + `A`/`B`; un pad por jugador (hasta 2 pads).
- **Niveles ocultos** ✔ — **NIVEL SECRETO: GENTLE HQ** (el refugio de la resistencia en la azotea de la torre, jefe Guardián Cero-G), desbloqueable al encontrar las 10 marcas GENTLE o con el código Konami; se juega desde SELECCIÓN DE NIVEL.

---

## 🕹️ Cómo jugar

| Acción | Jugador 1 | Jugador 2 (coop) |
|---|---|---|
| Moverse | `A` / `D` (en 1 jugador también flechas) | `←` / `→` |
| Apuntar arriba / abajo | `W` / `S` | `↑` / `↓` |
| Saltar | `Espacio` o `K` (en 1 jugador también `Z`) | `Shift derecho` o `Num 0` |
| Disparar (mantener) | `J` o `X` | `Enter` o `Num Enter` o `/` |
| Agacharse / bajar de plataforma | `S` (+ salto) | `↓` (+ salto) |
| Pausa | `Esc` o `P` | — |
| Silenciar | `M` | — |
| Pantalla completa | `F11` o botón en pantalla | — |

- **Joystick (gamepad):** pad 1 = Jugador 1, pad 2 = Jugador 2. Stick izquierdo o cruceta para moverse/apuntar, `A` saltar, `X` (o `RT`/`RB`) disparar, `Start` pausa. En menús: cruceta para elegir, `A` confirmar, `B` volver.
- **Celular/tablet:** aparecen botones táctiles (D-pad, SALTO, FUEGO, pausa) al primer toque.
- **Teclas de prueba (debug):** `F4` mata al jugador (probar respawn), `F5` daña al jefe un 20% (probar fases), `F6` salta al jefe, `F7` derrota al jefe, `F8` fuerza Game Over, `F9` desbloquea todo, `F10` muestra información de depuración.

### Secretos
- Una **marca GENTLE** (de la resistencia) escondida en cada nivel (+500 puntos y logro al encontrar las 10).
- **Código Konami** en el título: `↑ ↑ ↓ ↓ ← → ← → B A` → personaje secreto **EL GENTLEMAN** + todos los niveles.
- **Nivel secreto GENTLE HQ**: aparece en SELECCIÓN DE NIVEL al encontrar las 10 marcas GENTLE (o con Konami).
- **Rompé cajas** para conseguir armas y potenciadores; los **brutos** bloquean balas de frente (usá cohetes, láser o pegales por la espalda).

---

## 🛠️ Cómo se hizo

- **Motor:** Rust + [macroquad](https://macroquad.rs) 0.4. Render a un *render target* de 480×270 con `FilterMode::Nearest`, letterbox calculado por frame y cámara con seguimiento suave (y bloqueo de arena en jefes). Física a 60 Hz con acumulador de tiempo fijo.
- **Sin assets externos en runtime:** personajes enemigos, jefes, ítems, plataformas, HUD, fuente 5×7 y fondos procedurales de respaldo se dibujan con rectángulos; la música y los SFX se sintetizan a WAV en el arranque y se reproducen con el módulo de audio de macroquad.
- **Arte IA (Nano Banana 3, todo desde Gemini web):** arte clave del título, 10 fondos de nivel, 4 retratos de personaje, **5 láminas de historia**, 4 sprites de los héroes + **4 sprites apuntando arriba**, **10 sprites de jefes**, **10 sprites de enemigos**, 4 retratos para el HUD, **15 iconos de armas**, **4 ilustraciones de la guía**, **12 iconos de logros**, banner de ranking, **barril explosivo** y **5 iconos de objetos** (botiquín, botas, escudo, vida, caja). Los fondos e ilustraciones se reducen a 512×288 con paleta de 96 colores (`scripts/process_art.py`); los sprites con fondo croma verde se recortan y cuantizan a su altura de juego (`scripts/cut_sprite.py` para piezas únicas, `scripts/cut_sheet.py` para hojas de sprites en cuadrícula). Todo queda embebido en el `.wasm` con `include_bytes!`.
- **Persistencia:** ranking, logros, tags encontrados, nivel máximo desbloqueado, iniciales y ajuste de sonido en `localStorage` (en nativo, archivo `.sav`). Puente propio de `localStorage` en `web/mq_js_bundle.js` (sin wasm-bindgen).
- **Tests:** 21 tests unitarios de integridad de datos (`cargo test`): niveles, jefes, 15 armas, personajes, logros y ranking.

### Estructura

```
Cargo.toml              Proyecto Rust (binario gentle-force)
src/main.rs             Loop principal, render target 480×270 y letterbox
src/game.rs             Motor: jugadores, armas, enemigos, balas, pickups, checkpoints, HUD
src/bosses.rs           IA de los 10 jefes + sprites IA de jefes (con arte procedural de respaldo)
src/ui.rs               Pantallas: título, selector, niveles, ayuda, ranking, logros, pausa, game over, victoria
src/gfx.rs              Sprites IA de enemigos + procedurales de respaldo, items, plataformas, peligros
src/bg.rs               Temas y fondos (capa de ilustración IA + respaldo procedural)
src/art.rs              Carga de las ilustraciones IA embebidas (PNG)
src/audio.rs            Síntesis WAV: música chiptune por nivel, música de jefes, SFX
src/data.rs             Personajes, armas, enemigos, jefes, 10 niveles, logros
src/font.rs             Fuente bitmap 5×7
src/util.rs             RNG determinista, colores, matemática
src/tests.rs            Tests de integridad de datos
art/                    Ilustraciones IA procesadas + sprites (PNG)
web/                    index.html + bundle JS (con puente de localStorage) para la build web
docs/                   Build estática publicada en GitHub Pages
media/                  Tráiler (GIF/WebP) y capturas del juego
scripts/                build-web.sh, process_art.py, process_sprites.py, cut_sprite.py, cut_sheet.py, gem_take.sh, gem_pull.py, gem_take_payload.py, make_media.py, capture_server.py
native-libs/            Stub de imm32 + config de link para el build nativo con el toolchain GNU
.github/workflows/      CI: compila el .wasm en cada push
odd/tasks/              Documento de seguimiento ODD de la jam
```

## 📥 Descargas

- **Jugar online:** https://paulortpo.github.io/gentle-force-borough-breakers/
- **GitHub Releases:** https://github.com/paulortpo/gentle-force-borough-breakers/releases — incluye `gentle-force-windows.exe` (nativo) y `gentle-force-web.zip` (build web para servir localmente).

## 🚀 Compilar y correr

Requisitos: [Rust](https://rustup.rs) y el target de WebAssembly (`rustup target add wasm32-unknown-unknown`).

```bash
# Web (navegador)
bash scripts/build-web.sh            # compila wasm y arma docs/
python -m http.server 8080 -d docs   # abrí http://localhost:8080

# Escritorio (nativo)
cargo build --release   # genera target/release/gentle-force.exe
cargo run --release

# Tests
cargo test
```

> **Build nativo en Windows:** el repo incluye `native-libs/libimm32.a` (stub de las funciones IME que pide `winapi`, no usadas por el juego) y `.cargo/config.toml` con `-L native-libs`, para que el toolchain GNU de rustup enlace sin necesidad de un mingw-w64 completo. Verificado: genera `gentle-force.exe` (4 MB) y corre en escritorio con ventana 1280×720. La versión web no necesita nada de esto.

## 🏆 Créditos

- **Gentleman Game Jam** — comunidad de **Alan / Gentleman Programming** · [gentlemanprogramming.com](https://gentlemanprogramming.com/)
- Inspiración: **Fighting Force** (Core Design / Eidos, PS1, 1997) y los clásicos run & gun de los 90.
- **EL GENTLEMAN**: personaje pixel art de *Save Developer Day* y rosa neón de **gentlemanprogramming.com** (marca de la comunidad).
- Armas: homenaje a los nombres de *Call of Duty: Modern Warfare 2* (2009), adaptadas a este juego; sin recursos originales de otros juegos.
- Capos de la tecnología: personajes de parodia inspirados en los colores de Google, Apple y NVIDIA; sin relación con las empresas reales ni con personas reales.
- Desarrollo: **Pi + Gentle Shell / Gentle AI (ODD)**; ilustraciones con **Nano Banana 3** (Gemini web); pixel art, música y SFX procedurales en Rust.

## 📄 Licencia

[MIT](LICENSE) © 2025 paulortpo
