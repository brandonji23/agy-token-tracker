# agy-token-tracker

Plugin para **Antigravity CLI (`agy`)** que muestra el consumo de tokens (entrada, caché y salida) del último paso y acumulado de la sesión después de cada invocación del modelo, sin consumir tokens adicionales ni inyectar contexto al modelo.

## Requisitos

- [Node.js](https://nodejs.org/) instalado y disponible en `PATH`.
- Antigravity CLI (`agy`).

## Instalación en otro PC

Clona este repositorio dentro de la carpeta global de plugins de Antigravity:

### Windows (PowerShell)
```powershell
git clone https://github.com/brandonji23/agy-token-tracker.git "$env:USERPROFILE\.gemini\config\plugins\token-tracker"
```

### macOS / Linux
```bash
git clone https://github.com/brandonji23/agy-token-tracker.git ~/.gemini/config/plugins/token-tracker
```

Luego reinicia `agy`. El plugin se descubrirá y activará automáticamente.

## Activar / Desactivar

```bash
agy plugin disable token-tracker
agy plugin enable token-tracker
```

## Archivos

- `plugin.json` — Manifiesto del plugin.
- `hooks.json` — Hook `PostInvocation` que ejecuta `show_tokens.js`.
- `show_tokens.js` — Lee `transcriptPath` (`transcript.jsonl`) y renderiza el resumen con `metadata.user_markdown`.
