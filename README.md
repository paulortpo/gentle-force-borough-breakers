# Gentle Force: Borough Breakers

**Run & gun 2D en pixel art, escrito en Rust (macroquad), para la Gentleman Game Jam de la comunidad de Alan / Gentleman Programming.**

Inspirado en el espíritu de **Fighting Force** (PS1, 1997): acción urbana, personajes con estilo propio y ganas de limpiar el barrio. Universo, personajes, sprites, música y sonidos originales; el escenario es una **Nueva York moderna y muy grafiteada**.

| | |
|---|---|
| 🎮 **Jugá online** | https://paulortpo.github.io/gentle-force-borough-breakers/ |
| 📦 **Repositorio** | https://github.com/paulortpo/gentle-force-borough-breakers |
| 🦀 **Lenguaje** | Rust + [macroquad](https://macroquad.rs) (WebAssembly para navegador + binario nativo de escritorio) |
| 🧠 **IA** | Pi + arnés Gentle (ODD) para el desarrollo; **Nano Banana 3 vía Gemini web** para las ilustraciones de fondo/retrato; música chiptune y SFX sintetizados proceduralmente en Rust |
| ⏱️ **Tiempo de desarrollo** | Una sesión maratónica de jam |

## Cómo jugar

- **Mover:** A / D · **Apuntar:** W (arriba) / S (abajo) · **Saltar:** Espacio o K · **Disparar:** J (mantener)
- En 1 jugador también funcionan las flechas. **Pausa:** Esc o P · **Silencio:** M · **Pantalla completa:** F11 o el botón de la esquina.
- **Cooperativo local (2 jugadores):** J1 = A/D/W/S + J disparar + Espacio/K saltar · J2 = flechas + Enter disparar + Shift derecho / Num 0 saltar.
- **Celular / tablet:** los botones táctiles aparecen solos (D-pad, SALTO, FUEGO, pausa).
- **Código Konami** en el título: ↑ ↑ ↓ ↓ ← → ← → B A → desbloquea al personaje secreto **EL GENTLEMAN** y todos los niveles.

### Personajes (capos de la tecnología)

| Personaje | Empresa | Poder de marca |
|---|---|---|
| **EL BUSCADOR** | Google (azul, rojo, amarillo, verde) | *Búsqueda en 4 colores*: la SCAR-H dispara 4 balas de colores en abanico. |
| **EL CORE** | Apple (blanco, plata, negro, arcoíris) | *Ecosistema cerrado*: recibe 25% menos daño, invulnerabilidad más larga y escudos +50%. |
| **EL VERDE** | NVIDIA (verde neón / negro) | *Trazado de rayos*: sus balas rebotan una vez y hacen +20% de daño a jefes. |
| **EL GENTLEMAN** | Secreto (Konami) | *Clean Code*: los potenciadores duran el doble y empieza con una vida extra. |

### Armas (5 categorías, 7 armas inspiradas en *Call of Duty: Modern Warfare 2*)

- **SCAR-H** — disparo convencional, munición infinita.
- **ACR** — asalto rápido (pickup).
- **FAMAS** — ráfaga múltiple de 3 balas.
- **STRIKER** — escopeta automática de 5 perdigones.
- **INTERVENTION** — láser perforante.
- **LANZALLAMAS** — fuego a corta distancia.
- **RPG-7** — lanzacohetes explosivo.

Potenciadores: **velocidad**, **escudo** (protección), **vida extra** y **botiquín**. Rompé cajas para conseguirlos.

### Los 10 niveles (Nueva York, de punta a punta)

| # | Nivel | Mecánica nueva | Jefe |
|---|---|---|---|
| 1 | El Bronx | Introducción y combate básico | El Matón del Bronx |
| 2 | Tejados del Barrio | Francotiradores en las alturas y pozos entre azoteas | El Francotirador |
| 3 | Subway Fantasma | Plataformas móviles sobre las vías | El Tren Fantasma |
| 4 | Comisaría Blindada | Trampas de púas, láseres y torretas | Mechano-Warden |
| 5 | Puente Atascado | Vehículos enemigos (motoqueros) | El Segador del Puente |
| 6 | Invierno en la Ciudad | Superficies resbaladizas (hielo) | La Reina del Hielo |
| 7 | Depósito del Puerto | Cintas transportadoras | El Aplastador |
| 8 | Laboratorio Subterráneo | Enemigos mutantes y charcos de ácido | Alfa Mutante |
| 9 | Torre Cero-G | Gravedad reducida | Guardián Cero-G |
| 10 | Torre del Sindicato | Combate definitivo | El Rey del Sindicato (3 fases) |

- **10 tipos de enemigos**: matón, fusilero, francotirador, dron, bombardero, bruto con escudo, torreta, mutante, motoquero y kamikaze.
- **10 jefes**, cada uno con patrón propio; el final tiene **3 fases** (luchador → armadura mecánica → furia flotante).
- **3 vidas por partida**, invulnerabilidad temporal al recibir daño, checkpoints (banderas rosas), game over y ranking local.
- **Secretos**: un grafiti **GENTLE** escondido por nivel (+500 puntos, logro al encontrar los 10).
- **Extras**: cooperativo local, controles táctiles y responsive, pantalla completa, cajas destructibles, 10 logros, ranking local, cinemáticas de historia (intro por nivel + final), código Konami.

## Vista previa

| | |
|---|---|
| ![Título](art/title.png) | ![El Bronx](art/bg_bronx.png) |
| Arte clave del título (Nano Banana 3) | Nivel 1: El Bronx |
| ![Tejados](art/bg_rooftops.png) | ![Subway](art/bg_subway.png) |
| Nivel 2: Tejados del Barrio | Nivel 3: Subway Fantasma |

Las ilustraciones se generan con **Nano Banana 3** y se reducen a pixel art de 16 bits (512×288, 96 colores) con `scripts/process_art.py`.

**EL GENTLEMAN** usa el personaje pixel art de *Save Developer Day* y la rosa neón de [gentlemanprogramming.com](https://gentlemanprogramming.com/) (marca de la comunidad de Alan / Gentleman Programming).

Los sprites en juego de los 3 capos también se generaron con Nano Banana 3 (vista lateral, fondo croma) y se recortan a 44 px de alto con `scripts/process_sprites.py`; EL GENTLEMAN usa el sprite pixel art original de gentlemanprogramming.com.

## Tecnologías

- **Rust** (edición 2021) + **macroquad 0.4** (render 2D, audio, input, ventana).
- **WebAssembly** (`wasm32-unknown-unknown`) con el bundle JS mínimo de miniquad (`web/mq_js_bundle.js`, ampliado con un puente de `localStorage` para ranking/progreso).
- Render a un *render target* de 480×270 con escalado pixelado y letterbox (se ve nítido en cualquier pantalla).
- **Sin assets de arte procedural externo**: personajes, enemigos, jefes, HUD, plataformas y fondos de respaldo se dibujan con rectángulos en tiempo real; la música chiptune (13 pistas) y los 27 efectos se sintetizan a WAV en el arranque.
- **Ilustraciones IA**: arte clave del título, 10 fondos de nivel y 4 retratos de personaje generados con **Nano Banana 3** (Gemini web) y reducidos a paleta pixel art de 16 bits (512×288, 96 colores).

## Herramientas de IA utilizadas

- **Pi + Gentle Shell / Gentle AI (ODD)** como arnés de desarrollo y orquestación.
- **Nano Banana 3 (Gemini web)** para las ilustraciones (arte clave, fondos y retratos), procesadas con un script propio de reducción de paleta.
- Sin generadores externos de música: toda la banda sonora es síntesis procedural en Rust.

## Estructura

```
Cargo.toml            Proyecto Rust (binario gentle-force)
src/main.rs           Loop principal, render target 480x270 y letterbox
src/game.rs           Motor: jugadores, armas, enemigos, balas, pickups, checkpoints, HUD
src/bosses.rs         IA de los 10 jefes + arte pixel de jefes
src/ui.rs             Pantallas: título, selector, niveles, ayuda, ranking, logros, pausa, game over, victoria
src/gfx.rs            Sprites procedurales: personajes, enemigos, items, plataformas, peligros
src/bg.rs             Temas y fondos (procedurales de respaldo + capa de ilustración IA)
src/art.rs            Carga de las ilustraciones IA embebidas (PNG)
src/audio.rs          Síntesis WAV: música chiptune por nivel, música de jefes, SFX
src/data.rs           Personajes, armas, enemigos, jefes, 10 niveles, logros
src/font.rs           Fuente bitmap 5x7
src/util.rs           RNG determinista, colores, matemática
art/                  Ilustraciones IA procesadas (PNG 512x288)
web/                  index.html + bundle JS para la build web
docs/                 Build estática publicada en GitHub Pages
scripts/build-web.sh  Compila wasm y arma docs/
scripts/process_art.py Reduce las ilustraciones a pixel art
```

## Compilar y correr

Requisitos: [Rust](https://rustup.rs) y el target de WebAssembly (`rustup target add wasm32-unknown-unknown`).

```bash
# Nativo (escritorio)
cargo run --release

# Web (navegador)
bash scripts/build-web.sh          # genera docs/game.wasm
python -m http.server 8080 -d docs # abrí http://localhost:8080
```

## Créditos

- **Gentleman Game Jam** — comunidad de **Alan / Gentleman Programming**.
- Inspiración: **Fighting Force** (Core Design / Eidos, PS1, 1997) y los clásicos run & gun de los 90.
- Armas: homenaje a los nombres de *Call of Duty: Modern Warfare 2* (2009), adaptadas a este juego; sin recursos originales de otros juegos.
- Personajes de parodia inspirados en los colores de Google, Apple y NVIDIA; sin relación con las empresas reales ni con personas reales.
