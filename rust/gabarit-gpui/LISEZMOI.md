# gabarit-gpui

Les composants Gabarit pour [GPUI](https://gpui.rs), la bibliothèque d'interface de Zed, en Rust, dessinée par la
carte graphique : la base de l'app de bureau SkollN (Windows, Linux, Mac). Le rendu de référence est celui de
`swift/GabaritApple` ; `swift/GabaritGtk` sert de second modèle.

| Dossier, fichier        | Ce qu'il contient                                                                                         |
| ----------------------- | --------------------------------------------------------------------------------------------------------- |
| `src/tokens.rs`         | Les jetons, **générés** par `tools/tokens.py` depuis `tokens/gabarit.json` : ne pas modifier à la main.    |
| `src/theme.rs`          | Le thème clair ou sombre (`cx.theme()`), le sol et son ton (`set_ground`), les couleurs des barres sur le sol et celles du cadre sombre (en option), « Réduire la transparence », « Augmenter le contraste », IBM Plex, les styles de texte (`g_text`). |
| `src/tone.rs`           | Le ton d'un sol apporté par l'app (voile, encres, blanc du verre liquide), le calcul de `tools/tokens.py`. |
| `src/ground.rs`         | Le sol (`GGround`) : le dégradé et sa lumière, peints en image une fois (net, et flouté pour le verre), sous toute la fenêtre. |
| `src/glass.rs`          | Le verre de contenu (`GGlass` : thin, regular, thick) et le verre liquide (`GLiquidGlass`, `GGlassButton`, `GGlassTabs`). |
| `src/motion.rs`         | Le mouvement : durées (`QUICK` 0,15 s, `NORMAL` 0,25 s, `SLOW`, `GROUND` 0,45 s), ressorts (`SPRING`, `BOUNCY`, `SNAPPY`, `PAGE`, `SHARED`), `GMotion::page` et `GMotion::ground`, entrées et sorties (`GMotion`, `g_enter`, `g_exit`, `g_enter_on_change`, `g_collapse`), couleurs et calques qui fondent au survol ; « Réduire les animations » : de simples fondus courts. |
| `src/relief.rs`         | Le relief : carte posée (un verre depuis la 4.0), bouton en volume qui s'enfonce, creux, lueur, ombres.   |
| `src/button.rs`         | `GButton` (primary, glass_prominent, secondary/glass, ghost, danger, destructeur, solid), `GCloseButton`. |
| `src/controls.rs`       | `GToggle` (et `GSwitch`), `GCheckbox`, `GSlider`, `GStepper`.                                             |
| `src/picker.rs`         | `GPicker` : menu (la liste en `GMenu`, la coche sur le choix) ou pastilles.                               |
| `src/text_field.rs`     | `GTextInput` (l'état), `GTextField` (titre et cadre), `GFieldFrame` : une ligne ou plusieurs.             |
| `src/form.rs`           | `GForm`, `GFormSection`, `GFormRowButton`, `GLabeledContent`, `GFormButtons`, `GPageTitle`, les mesures. |
| `src/sheet.rs`          | `GSheet` (verre épais, sans contour) et `GSheetTitle`.                                                    |
| `src/hover.rs`          | Le survol (5.2) : `GHover` (voile, atténuation) et `GPurpose` : valider devient vert, supprimer rouge, blanc ou noir selon le contraste. |
| `src/icon_button.rs`    | `GIconButton` : une petite action en bout de ligne ou de barre, son nom en bulle d'aide.                 |
| `src/menu_row.rs`, `src/row_action.rs` | `GMenuRow` (ouvre une page), `GRowAction` (une action dans une carte), `GSettingRow`.       |
| `src/keyboard.rs`       | L'anneau du focus et la touche Tab (`GReachable`, `tab_navigation`).                                     |
| `src/corners.rs`        | Les coins arrondis de ce qui touche un bord : rangée, colonne, image, cadre bordé.                        |
| `src/zoom.rs`, `src/volume.rs` | L'ouverture d'une bulle depuis sa pointe ; `GVolumeSlider`.                                        |
| `src/menu.rs`           | `GMenu` (carte, sections, sous-menus, raccourcis, clavier), `GContextMenu` (clic droit), `GMenuButton`.   |
| `src/bars.rs`           | `GWindowHeader`, `GBarTitle`, `GNavTabs`, `GPageBand`, `GRailItem`, `GSidebarRow` : sur le sol, ou sur le cadre sombre (`framed()`). |
| `src/feedback.rs`       | `GBadge`, `GBanner`, `GToastCenter`, bulle d'aide, `GSkeleton`, `GTypingDots`, `GEmptyState`, `GUnreadBadge`. |
| `src/list.rs`           | `GLongList` (la liste virtualisée, sa barre de défilement), `GMessageRow`, `GInsetList` (sans séparateurs). |
| `src/chart.rs`          | Les graphes (5.3) : `GChart` (superposé, empilé, dos à dos ; les valeurs au survol ; un trou là où rien n'est mesuré), `GMetricTile`, `GGauge`, `GColumns`, `GSegmentedBar`, `GLegendRow`, `GUsageRow`. |
| `src/avatar.rs`         | `GAvatar` : photo ou initiales sur la couleur de la personne, anneau, non-lus, présence (`GPresence`), à deux.                                   |
| `src/bin/galerie.rs`    | La galerie : tous les composants, en clair et en sombre, sur le sol (`--ground aurore` : une ambiance).   |
| `fonts/`, `icons/`      | IBM Plex (SIL OFL, copie de celles de GabaritApple) ; les icônes Phosphor utiles (MIT), et quatre dessinées pour Gabarit. |
| `correctifs/`           | `gpui-pre-wgpu` corrigé : les émojis en couleur sous Linux (voir « Les correctifs de GPUI »).                |
| `captures/`             | Les captures de la galerie sur le Mac (et une sous Windows, une sous Linux).                              |
| `tests/`                | Les jetons contre `GTokens.swift` ; le ton et les rôles du sol ; le contraste des contrôles en verre ; la saisie (composition, UTF-16, émojis, arabe, hébreu, presse-papiers). |

## Le sol et le verre (4.0)

Un seul **sol** court sous toute la fenêtre, rail et en-tête compris : `GGround` (à poser sous toute la fenêtre), le sol
clair ou sombre de Gabarit selon l'apparence, ou celui de l'app (`theme::set_ground(Some(grounds::AURORE), …)`, son ton
calculé une fois par `tone::tone`). Dessus, **deux verres** : le verre de contenu (`GGlass`, `relief::card`) pour les
panneaux, le verre liquide (`GLiquidGlass`, les menus, les bulles d'aide, l'onglet ouvert, `GGlassButton`,
`GGlassTabs`) pour ce qui commande et flotte, **jamais pour le contenu**. La lumière est le bord des choses : plus de
trait autour des cartes ni entre les rangées ; le trait reste sur les contrôles (contour d'un champ, anneau du focus).

GPUI ne floute pas ce qui est derrière un élément. Mais sous le verre il n'y a que le sol, fixe : `ground.rs` en
calcule l'image une fois (640 points de côté, gardée par sol et par proportion de fenêtre), nette pour le sol,
floutée et saturée pour le verre, et chaque verre en peint la partie qui est sous lui, à sa place dans la fenêtre
(`Window::paint_image` et ses deux rectangles). La limite : un verre posé sur un autre verre ne floute pas celui de
dessous ; il se dessine `nested` (sa teinte et sa lumière). Une fenêtre qui flotte sur le bureau peut demander un vrai
flou au système (`WindowBackgroundAppearance::Blurred`).

Le cadre graphite de la 3.x reste possible : `framed()` sur `GWindowHeader`, `GPageBand`, `GRailItem`, `GBarTitle`,
`GCloseButton`. « Réduire la transparence » (`theme::set_reduce_transparency`) rend le verre dense ; « Augmenter le
contraste » (`theme::set_increase_contrast`) change le reflet en contour.

## Les contrôles en verre liquide, les rayons (4.1)

Les contrôles passent sur le verre liquide, avec la même lumière que le reste (en haut et en bas, jamais en
diagonale) :

- **Boutons** : capsules de verre liquide. `GButton` secondaire (et `.glass()`) : verre liquide clair, encre du sol ;
  `ghost()` : verre liquide fin, le second cran de l'encre ; `.primary()` : verre teinté de l'encre ;
  `.glass_prominent()` : verre teinté de l'accent (ou de son cran plus sombre là où le texte ne tiendrait pas 4,5:1).
  Le texte d'un verre teinté est blanc ou graphite, celui qui tient le mieux sur le pire point du sol
  (`glass::prominent_ink`). `danger()` reste rouge plein ; `.solid()` rend l'aspect opaque de la 4.0.
- **À l'appui** (`glass::control_glass`) : le verre s'éclaire (blanc à `CONTROL_PRESS_LIGHT`, sous la teinte d'un verre
  teinté) et grossit jusqu'à `CONTROL_PRESS_SCALE` (1,04) sur le ressort `BOUNCY`. GPUI n'a pas de transformation
  d'échelle pour une boîte : c'est le verre qui grandit autour du contenu (ses marges, en fractions de sa taille), le
  texte ne bouge pas. « Réduire les animations » : il s'éclaire sans grandir. L'appui suit le bouton de la souris
  (`motion::use_press`, `motion::on_press`) jusqu'au relâchement, même hors du contrôle.
- **Chips, étiquettes** (`GPicker::chips`, `GBadge`) : verre liquide fin (`GMaterial::LiquidThin`) ; la chip choisie en
  verre teinté de l'accent. Les compteurs (`GUnreadBadge`) et les pastilles restent pleins.
- **Contrôle segmenté** (`GGlassTabs`) : une piste de verre fin, et une lentille de verre liquide qui glisse d'un
  segment à l'autre sur le ressort `SHARED`.
- **Interrupteur, curseur** : piste inchangée ; le bouton devient du verre liquide tant qu'on le tient.
- **Champs** (`GFieldFrame`) : un creux de verre fin (`GMaterial::Hollow`), sans bordure ; au focus, le contour de
  l'accent (3:1). « Augmenter le contraste » : le contour toujours.
- Menus, bulles d'aide, toasts en verre liquide ; la feuille reste du verre de contenu épais (elle porte un
  formulaire : du contenu) ; avatars et présence pleins ; jamais de verre liquide pour une ligne de liste ou une bulle.

`tests/controls_glass.rs` vérifie le contraste du texte de chaque contrôle sur le pire point de chaque sol, au repos,
au survol et à l'appui.

**Les rayons** : quatre seulement dans les composants. La capsule (`radius::PILL`) pour ce qui commande (boutons,
chips, étiquettes, contrôle segmenté, champs d'une ligne, interrupteur, toast, bulle d'aide) ; `radius::GLASS` (22) pour
ce qui contient (panneaux, cartes, sections de formulaire, feuilles, menus, bandeaux) ; `radius::ROW` (14) pour ce qui
est posé dans un verre (lignes et leur sélection, lignes d'un menu, champ de plusieurs lignes, vignettes) ;
`radius::MD` (8) pour les petites choses (case à cocher, squelette). Avatars et pastilles : des cercles. Le cadre
sombre de la 3.x (`framed()`) et les boutons de fenêtre de Windows gardent les leurs.

## GPUI : la version

GPUI est épinglé à la révision **`344bcda06a42124147911e689684d48a8853ef6b`** de Zed (décembre 2026), par la crate
**`gpui-pre = "=0.3.16"`** de crates.io. La crate `gpui` publiée par Zed (0.2.2) n'a pas bougé depuis octobre 2025 :
elle ne suit pas Zed. `gpui-pre` est le même code, publié chaque semaine depuis le dépôt de Zed par l'équipe de
gpui-component (Longbridge) ; son `Cargo.toml` dit de quelle révision (`package.metadata.gpui-pre.zed-rev`). Elle évite
de cloner tout le dépôt de Zed (plusieurs gigaoctets) et donne une version exacte. Si cette publication s'arrêtait, on
passe à une dépendance git sur la même révision de Zed, sans rien changer d'autre.

Pour monter de version : changer `=0.3.16` dans `Cargo.toml` (les deux lignes `gpui-pre` et `gpui-pre-platform`), puis
relancer les tests et la galerie, et regarder les captures.

## Les correctifs de GPUI

`correctifs/gpui-pre-wgpu` est la crate `gpui-pre-wgpu` 0.3.16 de crates.io (le texte et le dessin de GPUI sous Linux),
avec un correctif, dans `src/cosmic_text_system.rs` (les passages marqués `GABARIT`) : **les émojis en couleur**. Sans
lui, ❤, 😂, ⏱ ou ☀ sortent en noir et blanc sous Linux : IBM Plex ne les a pas, et cosmic-text prend la première de
ses polices de repli qui les a, dans un ordre fixe où DejaVu Sans (et Noto Sans Symbols) passent avant Noto Color
Emoji. GPUI ne permet pas de mettre la police des émojis dans les replis d'une police (`FontFallbacks`) : il écarte
toute police sans « m », et la demande à la graisse du texte, qu'elle n'a pas. Le correctif ajoute la police des émojis
en couleur du système (Noto Color Emoji) à la fin des replis de chaque police, à sa propre graisse : ce qu'IBM Plex n'a
pas va d'abord à elle, jamais l'ASCII.

Il est branché par `[patch.crates-io]` dans `Cargo.toml` ; une app qui dépend de gabarit-gpui le reprend dans le sien
(SkollN : `rust/Cargo.toml`). Le Mac (Core Text) et Windows (DirectWrite) ne passent pas par cette crate. À la montée de
version de GPUI : recopier la nouvelle crate, y reporter les passages `GABARIT` (ou retirer le correctif si Zed l'a
fait), et regarder les émojis de la galerie sous Linux.

## Les jetons

```sh
python3 tools/tokens.py          # réécrit src/tokens.rs avec les autres plateformes
python3 tools/tokens.py --check  # vérifie qu'il est à jour
cargo test --test tokens         # vérifie qu'ils concordent avec GTokens.swift, et les polices avec GabaritApple
```

## Utiliser la crate

```rust
gpui_platform::application().with_assets(gabarit_gpui::GAssets).run(|cx| {
    gabarit_gpui::init(cx); // IBM Plex, le thème, les touches des champs
    // … ouvrir la fenêtre, puis : gabarit_gpui::theme::follow_system_appearance(window, cx);
});
```

Les composants sont des éléments GPUI : `GButton::new("enregistrer", "Enregistrer").primary().on_click(…)`. La valeur
d'un réglage reste au propriétaire (la vue), le composant la dessine et dit quand elle change (`on_change`). Un champ
de texte a son état dans une entité : `cx.new(|cx| GTextInput::new(cx).multi_line(3, 8))`.

## Mac

```sh
cd rust/gabarit-gpui
cargo run --bin galerie                          # la galerie, dans l'apparence du système
cargo run --bin galerie -- --page states --dark  # une page : glass, controls, states, forms, frame, feedback, sheet, menus, text, list, charts
cargo run --bin galerie -- --page glass --ground aurore   # sur une ambiance de tokens::grounds
cargo test                                       # jetons et saisie
./capture.sh                                     # les captures de chaque page, clair et sombre, dans captures/
GROUND=aurore ./capture.sh captures glass        # une page sur une ambiance : captures/glass-aurore.png
cargo build --release --bin galerie              # la galerie optimisée, sans symboles
./target/release/galerie --measure-start         # le temps jusqu'à la première image
./target/release/galerie --measure-list          # fait défiler les 10 000 messages dix secondes, puis les chiffres
cargo clean                                      # le dossier target/ pèse 1 à 3 Go
```

Il faut Xcode (le compilateur Metal compile les shaders de GPUI à la construction).

## Windows

Sur le PC, avec Rust et Visual Studio Build Tools 2022 (le C++ et le SDK Windows) :

```powershell
git clone -b gpui <dépôt Gabarit> Gabarit-gpui
cd Gabarit-gpui\rust\gabarit-gpui
cargo build --release --bin galerie
.\target\release\galerie.exe
.\target\release\galerie.exe --journal galerie.txt --measure-list   # le journal dans un fichier : pas de console
```

En release, la galerie n'a pas de console (`windows_subsystem = "windows"`) : ce qu'elle dit va dans le fichier donné
par `--journal`. Elle dessine elle-même les boutons de la fenêtre (réduire, agrandir, fermer), sur l'en-tête.

Vérifier depuis le Mac que tout compile pour Windows, sans le PC :

```sh
PATH="/opt/homebrew/opt/llvm/bin:$PATH" cargo check --target x86_64-pc-windows-msvc --all-targets
```

(`llvm-rc`, de Homebrew `llvm`, compile le manifeste Windows de GPUI.)

## Linux

GPUI y dessine par Vulkan (wgpu), sous X11 ou Wayland. Il faut les en-têtes `libxkbcommon-dev`,
`libxkbcommon-x11-dev`, `libwayland-dev`, `libxcb1-dev`, `libx11-xcb-dev`, `libvulkan-dev`, `libfontconfig-dev`, et un
pilote Vulkan (celui de la carte, ou `mesa-vulkan-drivers` : lavapipe, sur le processeur).

```sh
cargo build --release --bin galerie
./target/release/galerie
```

Dans la machine Podman du Mac (sans écran : Xvfb, et lavapipe pour Vulkan), depuis `rust/gabarit-gpui` :

```sh
podman run --rm -v "$PWD/../..":/gabarit:ro docker.io/library/rust:1-bookworm bash -c '
  apt-get update && apt-get install -y --no-install-recommends mesa-vulkan-drivers libvulkan-dev xvfb \
    libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libx11-xcb-dev libfontconfig-dev libfreetype-dev
  cp -r /gabarit/rust/gabarit-gpui /work && cd /work && cargo build --release --bin galerie
  export XDG_RUNTIME_DIR=/tmp/xdg && mkdir -p -m 700 $XDG_RUNTIME_DIR
  Xvfb :9 -screen 0 1280x860x24 & sleep 1
  DISPLAY=:9 ./target/release/galerie --measure-start --journal /dev/stdout'
```

Elle s'y construit (1 min 45 sur les 6 cœurs de la machine Podman) et s'y lance : la fenêtre s'ouvre et GPUI dessine sa
première image en 90 à 180 ms. Mais sous Xvfb la fenêtre reste noire à la capture (`xwd`), avec lavapipe en Vulkan
comme en OpenGL : la présentation de wgpu vers un serveur X sans accélération ne passe pas. Il reste à l'essayer sur
un vrai bureau Linux (X11 et Wayland), où elle passe par le pilote de la carte.

**La barre de titre dessinée par l'app.** Sous Linux, GPUI ne fait rien des `window_control_area` (elles n'agissent que
sous Windows et sur le Mac) : `bars::window_drag` déplace la fenêtre par un appui puis un mouvement sur la barre (comme
Zed), `bars::window_button_click` fait agir ses boutons (réduire, agrandir, fermer) ; `GWindowHeader` les prend tous
les deux. `bars::draws_window_buttons` dit si l'app dessine ces boutons : pas quand le gestionnaire de fenêtres encadre
la fenêtre (décorations du serveur : X11 sans compositeur, KDE). Une fenêtre aux décorations dessinées par l'app
(`WindowDecorations::Client`) arrondit elle-même ses coins (`bars::window_corner_radius`, 10 points comme Zed, 0 agrandie
ou collée) : GPUI ne découpe qu'en rectangle, chaque élément qui touche un coin s'arrondit
(`GWindowHeader::window_corners` pour l'en-tête).

Le test des jetons lit `../../swift/GabaritCommon/GTokens.swift` : il se lance depuis le dépôt entier.

## Accessibilité

GPUI, à cette révision, branche AccessKit : VoiceOver (Mac), Narrateur (Windows) et Orca (Linux, par AT-SPI) voient
l'arbre que les composants déclarent (`role`, `aria_label`, valeurs, états, actions). Chaque composant interactif de
Gabarit a son rôle et son nom ; le champ de texte expose son texte et sa sélection. Vérifié sur le Mac par l'API
d'accessibilité (l'arbre de la galerie, voir le compte rendu) ; pas encore avec VoiceOver à l'oreille, ni sous
Windows et Linux. Les limites sont dans le compte rendu du chantier.

## Le lissage du texte

Gabarit met le **lissage en gris** partout (`gabarit_gpui::init`) : c'est le plus proche du rendu du Mac. Sous Windows,
GPUI aurait sinon choisi ClearType (sous-pixels) pour la plupart des tailles. Une app peut choisir autrement après `init`
(`cx.set_text_rendering_mode`). Pour comparer avec la galerie : `GABARIT_TEXTE=cleartype` ou `GABARIT_TEXTE=gris`.
L'intensité (gamma, contraste) vient du réglage ClearType de Windows (`cttune`).
