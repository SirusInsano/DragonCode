# DragonCode

DragonCode is a custom-branded desktop build of **OpenCode Infinite (Rune)** — an OpenCode client that keeps a chat alive when the free-tier allowance runs out by rotating the exit route and resuming the same conversation automatically.

The engine is the same: the Rust `infinite-core` recovery/proxy stack, the native Rune desktop shell, and the TypeScript CLI/plugin surfaces. What changed here is the identity:

- **Name / UI / installer / docs:** DragonCode
- **Icon set:** crimson-gold dragon emblem (Windows `.ico`, macOS `.icns`, Linux PNGs, PWA icons)
- **Theme:** warm charcoal surfaces with a gold/red accent palette for the default desktop theme
- **Plugin UI:** DragonCode titles and toasts

## Credits

- Upstream fork: [jekooo/opencode-infinite](https://gitlab.com/jekooo/opencode-infinite) — rotation engine, Rune desktop shell, plugin.
- Upstream project: [OpenCode](https://github.com/anomalyco/opencode).

## Layout

| Path | What it is |
|---|---|
| `opencode-app/` | Main workspace: Rust Rune desktop (`packages/desktop`), Rust engine crates (`crates/infinite-core`, `crates/infinite-tokens`, `crates/rune-portable`), TypeScript CLI/server/TUI/SDK (`packages/*`) |
| `plugin/` | Standalone plugin (TUI + desktop GUI half) with rotation controls (`/infinite status | start | stop | new-ip | auto | warp | tor | proxy | direct | forget`) |
| `langs/`, `themes/` | Plugin locales and extra terminal themes |
| `docs/` | Build, release and architecture notes |

## Build

Requirements: Bun 1.4+, Rust stable with MSVC target on Windows.

```bash
cd opencode-app
bun install
cd packages/app && bun run build
cd ../cli && bun run build --single --baseline
cd ../.. && bun script/build-rune.ts --profile release-thin --out dist/rune --fast
```

The fast local loop (`--fast`) forces a local build (`0.0.1`, no updater). For a release bundle, drop `--fast` and set `OPENCODE_CHANNEL` / `OPENCODE_VERSION` as described in [`docs/build.md`](docs/build.md).

## Notes

- Environment variables, URL scheme, app IDs and package names keep the technical `opencode` identifiers so the build, updater and sidecar wiring stay compatible.
- `release/`, `SHA256SUMS` and the legacy Electron launchers still reference the original fork's download links until a new release is cut for this repository.
