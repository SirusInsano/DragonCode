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

```powershell
cd opencode-app
bun install
cd packages\desktop; powershell -ExecutionPolicy Bypass -File scripts\web.ps1 -NoServe; cd ..\..
cd packages\cli; bun run build --single --baseline; cd ..\..
bun script/build-rune.ts --profile release-thin --out dist/rune --fast
```

The fast local loop (`--fast`) forces a local build (`0.0.1`, no updater). For a release bundle, drop `--fast` and set `OPENCODE_CHANNEL` / `OPENCODE_VERSION` as described in [`docs/build.md`](docs/build.md).

## Auto-update

Release builds check GitHub Releases for updates:

- Feed: `https://github.com/SirusInsano/DragonCode/releases/latest/download/latest.json`
- Checks run automatically on launch and periodically in the background; a newer semver manifest is downloaded, verified by SHA-256, staged, and applied on restart (or on quit).
- Debug-build overrides: `OPENCODE_RUNE_UPDATE_FEED` (feed URL, e.g. `https://github.com/<owner>/<repo>` or a loopback test server) and `OPENCODE_RUNE_UPDATE_INITIAL_DELAY_MS`.

### Cutting a release

```powershell
cd opencode-app
pwsh script/release-dragoncode.ps1 -Version 2.68.0
```

This builds the web UI, CLI and Rune desktop with `channel=stable` / `version=2.68.0`, packs `opencode-rune-win-x64.zip`, regenerates `latest-rune.yml` and `release/opencode/desktop-rune/latest.json`, and uploads the archive plus `latest.json` to a GitHub Release tagged `v2.68.0`. Use `-SkipBuild` to reuse `dist/rune` and `-DryRun` to only assemble local manifests.

## Notes

- Environment variables, URL scheme, app IDs and package names keep the technical `opencode` identifiers so the build, updater and sidecar wiring stay compatible.
- The legacy Electron launchers and `SHA256SUMS` still reference the original fork's download links until a new release is cut for this repository.
