# MediaShelf

Covers side by side, that scroll from one edge of the page to the other, and the head of an album.

## `gbt-media-shelf`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it holds, for a screen reader. |
| `margin` | `number` | `0` | By how much it leaves its column on each side, in pixels. |

## `button[gbtMediaCard]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `width` | `number` | `140` | The side of its cover, in pixels. |

## `gbt-media-header`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `kind` | `string` | `required` | "Album", "Playlist". |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `glow` | `string \| null` | `null` | The colour of the light under its cover; the accent without. |

## Example

```html
<div style="display:grid;gap:18px;width:420px">
  <gbt-media-header kind="Album" title="Night walk" subtitle="Lea Martin" glow="#7a4e9c"><gbt-artwork cover [size]="150" tint="#7a4e9c" /><gbt-button size="small" text="Play" /></gbt-media-header>
  <gbt-media-shelf label="Recently played">
    <button gbtMediaCard type="button" title="Night walk" subtitle="Lea Martin"><gbt-artwork tint="#7a4e9c" /></button>
    <button gbtMediaCard type="button" title="Blue hour, the complete recordings" subtitle="Paul Noir"><gbt-artwork tint="#2f6f8f" /></button>
    <button gbtMediaCard type="button" title="Harbour" subtitle="Nina Vale"><gbt-artwork tint="#8f5a2f" /></button>
  </gbt-media-shelf>
</div>
```

## Accessibility

The shelf takes the keyboard to scroll; each cover is a button.
