# ColorBar

A bar of colour that marks what it stands beside: an appointment, a note.

**Selector**: `gbt-color-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string` | `'var(--accent)'` | Any CSS colour. |
| `glow` | `number` | `0` | The light it gives around it, in pixels. |
| `edge` | `number \| null` | `null` | Laid on the left edge of what holds it (`position: relative`), this far from its top and its bottom. |

## Example

```html
<div style="display:flex;gap:1rem;height:40px">
  <gbt-color-bar />
  <gbt-color-bar color="var(--color-success-vivid-base)" />
  <gbt-color-bar color="var(--color-error-vivid-base)" glow="8" />
</div>
```

## Accessibility

Decorative: say in the text what the colour means.
