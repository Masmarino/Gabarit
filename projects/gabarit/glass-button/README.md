# GlassButton

A round button of glass, for what floats and for a header's actions.

**Selector**: `button[gbtGlassButton], a[gbtGlassButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `aria-label` | `string` | `required` | Its name, for a screen reader. |
| `size` | `number` | `34` | Its diameter, in pixels. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <button gbtGlassButton type="button" icon="x" aria-label="Close"></button>
  <button gbtGlassButton type="button" icon="plus" aria-label="Add" size="44"></button>
</div>
```

## Accessibility

`aria-label` is required: the icon alone says nothing.
