# Passer à Gabarit 4.4

La 4.4 ne casse rien : un champ dont la présentation n'a pas de rangée se comporte comme en 4.3.0.

## 4.4.0 : les rangées d'un tableau dans un champ présenté

**GPUI :** un nouveau genre de marque, `GMarkKind::Row { edges, color, fill }`. Il sert à montrer un tableau écrit en
Markdown comme une vraie grille, sans changer le texte :

- la ligne se montre en chasse fixe ;
- ses barres et les espaces autour sont remplacés par des espaces (`GSegment::replaced`), si bien que les colonnes tombent
  juste ;
- chaque bord (`edges`) est à une place du texte source, et tant de lettres plus loin dans ce qui s'y montre ;
- la rangée est encadrée, de son premier bord à son dernier, sur la hauteur de la ligne ;
- un trait est tiré à chaque bord intermédiaire ;
- `fill` est un fond posé sous la sélection et sous le texte (l'en-tête, par exemple).

Les rangées qui se suivent partagent leur trait. `top` tire le trait du haut de la rangée ; on le retire pour une
rangée qui continue celle du dessus, par exemple le filet sous un en-tête. `first` et `last` marquent la première et la
dernière rangée : les coins du cadre y sont arrondis, et le cadre se ferme sur la dernière.

Le même passage ajoute `spacings` (`GLineSpacing { line, factor }`) à `GPresentation`. Les rangées d'une ligne y sont
plus hautes que son texte, d'un facteur donné, et le texte reste à sa taille, centré, avec le curseur à sa hauteur. Un
tableau y gagne de l'air autour de ses cellules.

Autre changement : un clic dans un segment remplacé va maintenant au bout le plus proche, et non plus toujours à sa fin.
Un clic dans la marge d'une cellule reste ainsi dans cette cellule. Les marques de début de ligne (`lead`) ne changent
pas : le curseur ne se met jamais devant.

Essai : `presentation.rs` (`a_table_row_has_its_edges_in_the_shown_text`).

**Web, Apple, Android :** rien.
