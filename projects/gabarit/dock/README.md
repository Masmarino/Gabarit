# Dock

A dock: tiles in a bar of liquid glass, with a mark under the open one. What is dragged, and where it goes, is the application's.

## `gbt-dock`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What the dock holds, for a screen reader. |

## `button[gbtDockTile], a[gbtDockTile]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `current` | `boolean` | `false` | The open one: a line under it. |
| `news` | `boolean` | `false` | Something new in it: a dot under it. |
| `drop` | `'before' \| 'after' \| 'into' \| null` | `null` | Where what one drags over it will go. |

## `button[gbtDockButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon ("add", "all"). |

## `gbt-dock-separator`

## Example

```html
<gbt-dock label="Communities">
  <button gbtDockTile type="button" aria-label="Marmots" [current]="true"><gbt-artwork [size]="30" [radius]="10" label="" /></button>
  <button gbtDockTile type="button" aria-label="Readers, 2 mentions" [news]="true"><gbt-artwork [size]="30" [radius]="10" label="" /><gbt-mention-count corner [count]="2" /></button>
  <button gbtDockTile type="button" aria-label="Cooks" drop="into"><gbt-artwork [size]="30" [radius]="10" label="" /></button>
  <gbt-dock-separator />
  <button gbtDockButton type="button" icon="plus" aria-label="Join a community"></button>
</gbt-dock>
```

## Accessibility

A navigation landmark of native buttons or links: name each tile with an `aria-label`, news and mentions included.
