# IconTile

An icon, or a figure, in the middle of a disc or a rounded square of its colour.

**Selector**: `gbt-icon-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | The icon in its middle. |
| `text` | `string` | `''` | A figure or a few letters in place of the icon. |
| `size` | `number` | `32` | Its side, in pixels. |
| `iconSize` | `number \| null` | `null` | The icon's own size (half the tile otherwise). |
| `radius` | `number \| null` | `null` | A rounded square of this radius, in place of the disc. |
| `tint` | `string \| null` | `null` | The icon's colour; the ground is a trace of it. |
| `ground` | `string \| null` | `null` | A ground of its own. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <gbt-icon-tile icon="file" />
  <gbt-icon-tile icon="calendar" [radius]="8" tint="var(--color-success-text)" />
  <gbt-icon-tile text="1" />
</div>
```
