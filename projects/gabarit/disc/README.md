# Disc

A disc: a colour, two colours, an icon.

**Selector**: `gbt-disc`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `size` | `number` | `36` | Its diameter, in pixels. |
| `color` | `string \| null` | `null` | Any CSS colour. |
| `to` | `string \| null` | `null` | A second colour: the disc goes from the first to it. |
| `rim` | `string \| null` | `null` | A line of one pixel at its edge. |
| `glow` | `number` | `0` | The light around it, in pixels, in its colour. |
| `icon` | `string \| null` | `null` | The icon in its middle. |
| `iconSize` | `number` | `16` | The icon's size. |
| `ink` | `string \| null` | `null` | The icon's colour. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <gbt-disc color="var(--bg-track)" icon="lock" />
  <gbt-disc color="#c2502d" to="#4c5bd4" size="48" icon="sparkles" iconSize="22" ink="#fff" />
  <gbt-disc color="var(--color-success-vivid-base)" size="12" glow="8" />
</div>
```
