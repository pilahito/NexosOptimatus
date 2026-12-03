# NexosOptimatus

**Optimizador de Windows 11 hecho en Rust: nativo, de código abierto y sin muros de pago.**
Un único `.exe` con interfaz gráfica, cambios reversibles y punto de restauración antes de tocar nada.

> 🇬🇧 **English:** NexosOptimatus is a free, open-source Windows 11 optimizer written in Rust. Interface in Spanish, English, Chinese and Russian. Every change is logged and reversible.

Autor: **David** ([@pilahito](https://github.com/pilahito)) · ☕ [Apoya el proyecto en Ko-fi](https://ko-fi.com/pilahito)

![Modos](docs/capturas/modos.png)

## Qué hace

| Sección | Qué hace |
|---|---|
| **Panel** | Anillos de CPU, RAM, GPU (uso y temperatura con `nvidia-smi`) y disco C:, accesos rápidos, gráfica de 3 minutos y monitor flotante siempre visible |
| **Modos** | 5 perfiles acumulativos: **L0 · Fábrica**, **L1 · Blindaje de privacidad**, **L2 · Ajuste equilibrado** (recomendado), **L3 · Baja latencia** y **L4 · Competitivo**. Cada uno explica qué cambia y sus efectos secundarios |
| **Información** | Sugerencias de 1 clic, hardware por pestañas, ranuras de memoria dibujadas, informe HTML o en texto |
| **Privacidad · Rendimiento · Gaming · Interfaz · Red** | Unos 85 ajustes en 2 columnas. Cada tarjeta muestra la clave técnica que toca (registro, servicio o `powercfg`) |
| **Servicios · Permisos** | 31 servicios con su tipo de inicio y los permisos generales de Windows (cámara, micrófono, ubicación…) |
| **Limpieza** | Temporales, cachés de shaders (NVIDIA, AMD, Steam), navegadores, Discord, Spotify, volcados y DISM. Solo archivos con más de 24 h |
| **Compresión** | Comprime juegos y programas con `compact.exe /EXE` (XPRESS 4K/8K/16K o LZX): ocupan menos y siguen funcionando |
| **Arranque** | Programas que se abren con Windows |
| **Debloat** | Quitar apps preinstaladas y políticas reversibles para **Edge**, **Brave** y **Firefox** |
| **Instalar apps** | 239 programas instalables con **winget** (oficial de Microsoft), varios a la vez, con detección de los ya instalados y «Actualizar todo» |
| **Lanzador de juegos** | Steam, Epic y Prism Launcher con perfil por juego: prioridad, energía al máximo, pausa de indexación, liberar RAM y argumentos |
| **Herramientas** | SFC, DISM, comprobar disco, liberar memoria en espera, punto de restauración y accesos a herramientas de Windows |
| **Configuración** | Idioma (español, English, 中文, Русский), 4 temas y 6 colores de acento, iniciar con Windows, actualizaciones desde GitHub y Ko-fi |

## Capturas

| Panel | Ajustes con su clave técnica |
|---|---|
| ![Panel](docs/capturas/panel.png) | ![Ajustes](docs/capturas/ajustes.png) |
| **Instalar apps (winget)** | **Configuración: idioma, tema y color** |
| ![Instalar apps](docs/capturas/instalar.png) | ![Configuración](docs/capturas/configuracion.png) |

*Capturas tomadas en una pantalla virtual sin Windows, por eso los medidores aparecen vacíos.*

## Cómo se usa

- Los interruptores **no cambian nada al momento**: quedan *Pendientes* y se aplican todos juntos con **Aplicar cambios (N)**.
- **Ctrl+K** abre el buscador global de ajustes.
- La consola inferior muestra cada acción con su hora `[HH:MM:SS]`.

## Seguridad

- Antes del primer cambio crea el punto de restauración **Pre-Optimizacion-Pro**; si falla, no aplica nada.
- Cada ajuste guarda su valor anterior en `%LOCALAPPDATA%\TitanOptimizer\cambios.log` y vuelve exactamente a él al desactivarlo.
- Pruebas automáticas garantizan que **nunca** toca Defender, Windows Update, Xbox/Gaming Services, Office, WSL, audio, Bluetooth ni Microsoft Store.
- No toca los procesos de juegos con EasyAntiCheat o BattlEye.
- Las políticas de navegador muestran «Administrado por tu organización» mientras estén puestas.

## Compilar

Requiere [Rust](https://rustup.rs) en Windows 10/11.

```powershell
git clone https://github.com/pilahito/NexosOptimatus
cd NexosOptimatus
cargo build --release
.\target\release\nexos-optimatus.exe   # ábrelo como administrador
```

```powershell
cargo test      # 58 pruebas
cargo clippy    # sin avisos
```

## Repositorios y proyectos usados

Gracias a todos estos proyectos. Si te sirven, dales una estrella ⭐.

| Proyecto | Licencia | Qué se usó |
|---|---|---|
| [GameTechDev/PresentMon](https://github.com/GameTechDev/PresentMon) | MIT | Se incluye `PresentMon.exe` 2.3.1 sin cambios para medir FPS (media, 1 % y 0,1 % bajo) en Juegos. Licencia en `assets/licencias/PresentMon-MIT.txt` |
| [ChrisTitusTech/winutil](https://github.com/ChrisTitusTech/winutil) | MIT | Datos de parte de los ajustes de privacidad, interfaz y juegos, y la lista de 239 apps de winget. Licencia en `assets/licencias/WinUtil-MIT.txt` |
| [emilk/egui](https://github.com/emilk/egui) (eframe, egui_extras) | MIT / Apache-2.0 | Toda la interfaz gráfica |
| [image-rs/image](https://github.com/image-rs/image) | MIT / Apache-2.0 | Carga de carátulas de juegos |
| [rsms/inter](https://github.com/rsms/inter) | OFL-1.1 | Tipografía. Licencia en `assets/fuentes` |
| [phosphor-icons/core](https://github.com/phosphor-icons/core) | MIT | Iconos (subconjunto). Licencia en `assets/fuentes` |
| [amPerl/egui-phosphor](https://github.com/amPerl/egui-phosphor) | MIT / Apache-2.0 | Tabla de códigos de los iconos |
| [IridiumIO/CompactGUI](https://github.com/IridiumIO/CompactGUI) | GPL-3.0 | Solo inspiración de la sección Compresión. Código propio sobre `compact.exe` |
| [henrypp/memreduct](https://github.com/henrypp/memreduct) y [IgorMundstein/WinMemoryCleaner](https://github.com/IgorMundstein/WinMemoryCleaner) | GPL-3.0 | Solo como referencia de la API de Windows para liberar memoria. Código propio |
| [Atlas-OS/Atlas](https://github.com/Atlas-OS/Atlas) | GPL-3.0 | Idea original: optimizar Windows sin romper lo esencial. Sin código copiado |
| [brave/brave-core](https://github.com/brave/brave-core) | MPL-2.0 | Ruta oficial de las políticas de Brave en el registro |

Documentación oficial consultada: Microsoft Learn (políticas de Edge, `powercfg`, `winget`, optimizaciones para juegos en ventana), Brave Help Center (políticas de grupo) y la referencia de políticas empresariales de Mozilla Firefox.

## Apoyar

NexosOptimatus es gratis y lo seguirá siendo. Si te ayuda, puedes invitarme a un café en **[ko-fi.com/pilahito](https://ko-fi.com/pilahito)**.

## Licencia

[MIT](LICENSE) © 2026 David (pilahito). Los componentes de terceros conservan sus licencias (ver la tabla de arriba).
