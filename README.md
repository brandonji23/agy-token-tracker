# agy-token-tracker

Plugin en **Rust** para **Antigravity CLI (`agy`)** que muestra el consumo de tokens (entrada, caché y salida) en tiempo real tanto en el chat como en un **panel lateral TUI ultraligero** (~2–5 MB de RAM) en Windows Terminal.

## Requisitos

- [Rust / Cargo](https://rustup.rs/) para compilar e instalar el binario.
- Antigravity CLI (`agy`).
- Windows Terminal (`wt`) para abrir el panel lateral automáticamente con `token-tracker open`.

## Instalación

Clona el repositorio en la carpeta global de plugins de Antigravity e instala el binario:

### Windows (PowerShell)
```powershell
git clone https://github.com/brandonji23/agy-token-tracker.git "$env:USERPROFILE\.gemini\config\plugins\token-tracker"
cargo install --path "$env:USERPROFILE\.gemini\config\plugins\token-tracker" --force
```

### macOS / Linux
```bash
git clone https://github.com/brandonji23/agy-token-tracker.git ~/.gemini/config/plugins/token-tracker
cargo install --path ~/.gemini/config/plugins/token-tracker --force
```

Luego reinicia `agy`. El plugin se descubrirá y activará automáticamente.

## Uso del panel lateral

Abre el panel lateral a la derecha en tu ventana actual de Windows Terminal:

```powershell
token-tracker open
```

Puedes ajustar el ancho del panel (por defecto `0.28` = 28%):

```powershell
token-tracker open --size 0.30
```

Atajos dentro del panel:
- `q` / `Esc`: cerrar el panel
- `m`: cambiar modo de la gráfica *sparkline* (`Total/paso`, `In+Out/paso`, `Output/paso`)
- `r`: forzar refresco manual

Otros comandos:
- `token-tracker tui`: ejecuta la TUI directamente en la terminal actual.
- `token-tracker status`: imprime el resumen actual en texto plano.

## Activar / Desactivar el plugin

```bash
agy plugin disable token-tracker
agy plugin enable token-tracker
```

## Archivos

- `plugin.json` — Manifiesto del plugin.
- `hooks.json` — Hooks `SessionStart` y `PostInvocation` que ejecutan `token-tracker hook`.
- `Cargo.toml` / `src/` — Código fuente en Rust (`ratatui` + `crossterm`).
- `show_tokens.js` — Script heredado en Node.js (conservado como referencia).
