# Artwork

The cover of an album, of a list, the photo of an artist; its drawing in its own colour until the picture comes.

**Selector**: `gbt-artwork`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `size` | `number` | `140` | Its side, in pixels. |
| `picture` | `string \| null` | `null` | The address of the cover. |
| `label` | `string` | `''` | What the picture shows; empty when a title is beside it. |
| `tint` | `string \| null` | `null` | The colour of its drawing until the picture comes. |
| `icon` | `string` | `'music'` | Shown without a colour nor a picture. |
| `round` | `boolean` | `false` | An artist: a disc. |
| `radius` | `number \| null` | `null` | Its corners (a tenth of its side otherwise). |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <gbt-artwork size="96" />
  <gbt-artwork size="96" tint="#a3452c" />
  <gbt-artwork size="96" tint="#2d6f8f" [round]="true" />
</div>
```

## Accessibility

`label` is the picture's alternative; leave it empty when the title is written beside it.
