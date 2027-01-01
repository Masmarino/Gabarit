# Gabarit

[![CI](https://github.com/Masmarino/Gabarit/actions/workflows/ci.yml/badge.svg)](https://github.com/Masmarino/Gabarit/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/%40masmarino%2Fgabarit)](https://www.npmjs.com/package/@masmarino/gabarit)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

One design system for the web, the desktop and the phone: the same tokens, the same components, the same names.

| Platform                | Library         | Folder                  | Gallery                                   |
| ----------------------- | --------------- | ----------------------- | ----------------------------------------- |
| Web                     | Angular         | `projects/gabarit`      | `./scripts/storybook.sh`                  |
| Mac, Windows, Linux     | GPUI (Rust)     | `rust/gabarit-gpui`     | `./scripts/gpui.sh`                       |
| iPhone, iPad, Mac       | SwiftUI         | `swift/GabaritApple`    | `./scripts/swiftui.sh`                    |
| Android                 | Jetpack Compose | `android/gabarit`       | pictures: see [Checks](#checks)           |

An editor that reads `.vscode/tasks.json` (Kiln, VS Code) offers the three galleries among the project's tasks.

## Install

**Web** — the components, tokens and accessibility notes are in [the package's README](projects/gabarit/README.md).

```bash
npm install @masmarino/gabarit
```

**SwiftUI** — add `https://github.com/Masmarino/Gabarit` in Xcode, use `GabaritApple`, and call `GFonts.register()`
once at launch. `GabaritCommon` holds the tokens as plain values, without SwiftUI.

**Compose** — JitPack builds the library from the tags.

```kotlin
// settings.gradle.kts: maven("https://jitpack.io") { content { includeGroup("com.github.Masmarino") } }
implementation("com.github.Masmarino:Gabarit:1.0.14")
```

**GPUI** — by path or by git tag; see [its README](rust/gabarit-gpui/LISEZMOI.md).

## Organisation

A component's folder says what it is made of. On the web the folder is the import, so it stays flat, and Storybook
shows the level.

| Level       | What it holds                                                                  |
| ----------- | ------------------------------------------------------------------------------ |
| foundations | tokens, grounds, glass, relief, corners, motion                                |
| atoms       | one thing: a button, a dot, an avatar                                          |
| molecules   | a few atoms with one purpose: a row, a bubble, a search field                  |
| organisms   | a whole part of a screen: a composer, a calendar, a menu                       |
| layouts     | where the parts go: the app's shell, a side column, a window, a sheet          |
| pages       | whole screens without their content, which the application gives               |

An application lays its data in Gabarit's components and draws nothing itself: what is missing is added here.

## Tokens

`tokens/gabarit.json` is the one source of the colours, radii, spacings, texts, shadows and animations, and
`tokens/symbols.json` of the icons' names. `npm run tokens` writes them for every platform: never edit a file that
says it is generated.

The generator also computes, for each ground, the veil and the inks that keep 4.5:1 for a text and 3:1 for an edge.
`npm run tokens -- --check`, run by the CI, fails when a generated file is out of date or a contrast is not held.

## Checks

| What    | Command                                                                                          |
| ------- | ------------------------------------------------------------------------------------------------ |
| Tokens  | `npm run tokens -- --check`                                                                      |
| Web     | `npm run lint && npm run states && npm test && npm run build`                                    |
| Swift   | `swift test`                                                                                     |
| Compose | `cd android && ./gradlew :gabarit:testDebugUnitTest` (draws `android/gabarit/build/galerie`)     |
| GPUI    | `cd rust/gabarit-gpui && cargo fmt --check && cargo clippy --all-targets && cargo test`          |

`./scripts/swiftui.sh <folder>` draws the SwiftUI gallery to pictures, to compare two versions.

## Release

1. Bump the version in `package.json`, `package-lock.json` (twice), `projects/gabarit/package.json`,
   `projects/gabarit/src/lib/version.ts`, `projects/gabarit/src/lib/public-api.spec.ts`,
   `rust/gabarit-gpui/Cargo.toml` and its `Cargo.lock`, and the Compose line above.
2. Run the checks, push `main`, then push the tag `vX.Y.Z`: `release.yml` publishes the npm package.

## License

MIT.
