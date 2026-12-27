# Dot

A dot of colour: something unread, a role or a list, a state.

**Selector**: `gbt-dot`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `size` | `number` | `8` | Its diameter, in pixels. |
| `color` | `string` | `'var(--accent)'` | Any CSS colour. |
| `glow` | `number` | `0` | The light it gives around it, in pixels. |
| `rim` | `number` | `0` | A ring of the ground around it, in pixels, when it lies on a picture. |
| `rimColor` | `string` | `'var(--bg-principal)'` | The ring's colour. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <gbt-dot />
  <gbt-dot color="var(--color-success-vivid-base)" glow="6" />
  <gbt-dot color="var(--color-error-vivid-base)" size="12" rim="2" />
</div>
```

## Accessibility

Decorative: the row it is in says what it means.
