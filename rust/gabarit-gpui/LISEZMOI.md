# gabarit-gpui

Les composants Gabarit pour [GPUI](https://gpui.rs), la bibliothèque d'interface de Zed, en Rust. Ils servent les apps
de bureau sous macOS, Windows et Linux.

## Utiliser la crate

```rust
gpui_platform::application().with_assets(gabarit_gpui::GAssets).run(|cx| {
    gabarit_gpui::init(cx); // les polices, le thème, les touches des champs
    // ouvrir la fenêtre, puis : gabarit_gpui::theme::follow_system_appearance(window, cx);
});
```

Un composant est un élément GPUI : `GButton::new("save", "Enregistrer").primary().on_click(…)`. La valeur d'un réglage
reste à la vue, le composant la dessine et dit quand elle change (`on_change`). Un champ de texte garde son état dans
une entité : `cx.new(|cx| GTextInput::new(cx).multi_line(3, 8))`.

Sous toute la fenêtre court un seul sol (`GGround`) : celui de Gabarit, clair, sombre ou noir, ou une ambiance
(`theme::set_ground`). Les composants prennent leurs couleurs dans `cx.theme()`.

## Le code

| Dossier           | Ce qu'il contient                                                                        |
| ----------------- | ---------------------------------------------------------------------------------------- |
| `src/foundations` | Les jetons, le thème, le sol, le verre, le mouvement, le survol, le clavier               |
| `src/atoms`       | Les plus petits composants : bouton, champ, interrupteur, avatar, étiquette               |
| `src/molecules`   | Quelques atomes ensemble : ligne, carte, menu, onglets, recherche                         |
| `src/organisms`   | Les grands ensembles : formulaire, feuille, calendrier, lecteur, graphes, appel           |
| `src/layouts`     | La fenêtre, le défilement, les calques                                                    |
| `src/pages`       | Les pages entières                                                                        |
| `src/bin/galerie` | La galerie                                                                                |
| `fonts`, `icons`  | IBM Plex (SIL OFL) et les icônes Phosphor (MIT)                                           |

Un niveau n'utilise jamais celui du dessus (`tests/levels.rs`). `src/foundations/tokens.rs` est généré par
`tools/tokens.py` : ne pas le modifier à la main.

## La galerie

```sh
cargo run --bin galerie                                       # tous les composants, avec une recherche
cargo run --bin galerie -- --page button --dark               # un composant, en sombre
cargo run --bin galerie -- --page button --ground aurore      # sur une ambiance
cargo run --release --bin galerie -- --measure-start          # le temps jusqu'à la première image
cargo run --release --bin galerie -- --measure-list           # le défilement de 10 000 messages
./capture.sh <dossier> button menu                            # des captures, en clair et en sombre (macOS)
```

`--journal <fichier>` écrit les mesures dans un fichier : sous Windows, la galerie optimisée n'a pas de console.

## Construire et vérifier

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

- **macOS** : Xcode, dont le compilateur Metal sert à la construction.
- **Windows** : Visual Studio Build Tools (C++ et SDK Windows).
- **Linux** : un pilote Vulkan et les en-têtes `libxkbcommon-dev`, `libxkbcommon-x11-dev`, `libwayland-dev`,
  `libxcb1-dev`, `libx11-xcb-dev`, `libvulkan-dev`, `libfontconfig-dev`.

## La version de GPUI

GPUI vient de `gpui-pre`, le code de Zed publié chaque semaine à une révision nommée, à une version exacte. Pour en
changer : modifier les lignes `gpui-pre` et `gpui-pre-platform` de `Cargo.toml`, reporter le correctif ci-dessous, puis
relancer les tests et regarder la galerie.

`correctifs/gpui-pre-wgpu` est la crate du même nom avec un correctif (les passages `GABARIT` de
`src/cosmic_text_system.rs`) : sous Linux, les émojis sortent en couleur. Une app qui dépend de cette crate reprend le
`[patch.crates-io]` dans son propre `Cargo.toml`.
