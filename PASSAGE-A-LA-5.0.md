# Passer à Gabarit 5.0

La 5.0 change l'apparence par défaut : **le plat remplace le verre liquide**. Rien n'est supprimé de l'API, mais ce que
l'on voit change partout. Pour garder la 4.x, un seul réglage, posé une fois au démarrage.

## Ce qui change à l'écran

- **Les panneaux, les cartes, les listes** sont des surfaces pleines avec un trait fin (l'encre à 14 %). Plus de flou, plus
  de reflet sur le bord, plus d'ombre. Leur teinte se détache du fond par la teinte : **un peu plus sombre qu'un fond clair,
  un peu plus claire qu'un fond sombre** (l'encre posée dessus, à 4 %, 7 % ; ce qui flotte seul, menu, feuille, barre, est
  opaque, décalé de 7 %).
- **Les boutons, les puces, les champs** sont une trace d'encre et un trait fin ; plus de volume, de lumière ni de lueur.
  Le survol et l'appui ajoutent un voile. Le bouton principal est sa teinte, pleine.
- **Les rayons sont plus petits** : `row` 14 → 8, `glass` 22 → 12, `pill` 100 → 8. Un nouveau `full` (9999) donne la
  capsule ou le rond là où on la veut : un interrupteur, la barre de saisie d'un message et ses boutons.
- **Le fond (le sol, l'ambiance) reste** : seules les surfaces posées dessus changent.

## Ce que ça casse

- Tout ce qui s'appuyait sur `radius::PILL` / `GRadius.pill` pour avoir une capsule n'en a plus. Utiliser `radius::FULL` /
  `GRadius.full`. Côté Apple, `Capsule()` donne toujours une capsule ; `GControlShape()` suit le style.
- Le verre du système (`glassEffect`, `.buttonStyle(.glass)`) n'est plus utilisé par Gabarit. Une app qui l'emploie
  elle-même garde le sien, hors du style.
- Les ombres de cartes et de barres disparaissent (`card_shadow`, `bar_shadow`, `floating_shadow` … vides en plat).
- Les captures et les galeries changent d'un bout à l'autre : à refaire.

## Garder l'apparence 4.x

- **GPUI :** `gabarit_gpui::set_flat(false, cx)` (ou `GTheme.flat = false`), au démarrage.
- **Apple :** `GStyle.flat = false` avant la première vue.
- **Android :** `GStyle.flat = false` avant `setContent`.
- **Web :** `$flat: false` à la première charge des jetons (`@use '@masmarino/gabarit/tokens' with ($flat: false);`). Les mixins `glass`, `liquid-glass`, `floating-glass`, `prominent-glass`, `glass-hollow` et le relief (`raised`, `ink`…) deviennent plats ; la 4.x reste dans `glass-4`, `liquid-glass-4`, `glass-hollow-4`.
- Les rayons de 4.x ne reviennent pas avec le réglage : ce sont des jetons. Pour les retrouver, épingler la 4.4.1.

## Ce qui est supprimé

- **`GabaritGtk`** (GTK 4, Linux) et **`GabaritWinUI`** (ressources XAML de WinUI 3, Windows), avec `CGtk`, `galerie/gtk`,
  `tools/xaml_check.py` et `tools/states_check.py`. Windows et Linux passent par `gabarit-gpui`.
- `tools/tokens.py` ne produit plus les feuilles de style GTK ni les fichiers XAML ; `tools/phosphor.py` ne prépare plus
  que les polices d'Android et `tokens/phosphor-glyphs.json`.
- Celui qui a besoin de l'un ou l'autre épingle la 4.4.1. `GSymbols` garde ses accesseurs de caractères (`glyph(for:)`).

## Ce qui est ajouté

- Jetons `glass.flat` : `surface` 0,94, `line` 0,14, `lineStrong` 0,28 ; `radius.full`.
- GPUI : `GTheme::flat`, `set_flat`, `glass::flat_radius` (un rayon au-delà de `GLASS` devient `PILL`, sauf `FULL`).
- Apple : `GStyle`, `GControlShape`, `GFlatSurface`, `GFlatRoundButtonStyle`.
- Android : `GStyle`, `gFlatFill`, `gFlatOpaque`, `gFlatLine`, `gFlatShadow`.

- Web : `$radius-pill` vaut 8 px en plat (onglets, segmenté, saisie, recherche) ; l'interrupteur et le curseur gardent leur forme. Les histoires Storybook qui écrivent le verre en ligne n'ont pas été refaites.

## Ce qui reste à faire avant la publication

- la validation à la main par Florian, sur Mac, Windows et Linux (le bureau GPUI).
