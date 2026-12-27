# OverlayPill

A name written on an image: a face, a shared screen. Dark whatever the theme.

**Selector**: `gbt-overlay-pill`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `''` | The name written on the image. |
| `icon` | `string \| null` | `null` | Before the name. |
| `iconColor` | `string \| null` | `null` | That icon's colour (the name's otherwise). |
| `size` | `'compact' \| 'regular' \| 'bar'` | `'regular'` | `compact` on a small tile, `bar` as high as the buttons of a full screen. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#5a6b7a">
  <gbt-overlay-pill label="Marie" icon="mic-off" iconColor="#ff9c8a" />
  <gbt-overlay-pill label="Sam" size="compact" />
  <gbt-overlay-pill label="Shared screen" icon="monitor" size="bar" />
</div>
```

## Accessibility

The icon is decorative: a state it shows (muted) must be said by the tile it is on.
