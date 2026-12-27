# LogoTile

The square of a community, of a server: its picture, else its initials on its colour.

**Selector**: `gbt-logo-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `initials` | `string` | `required` | One or two letters, shown without a picture. |
| `color` | `string` | `'var(--primary)'` | Its colour. |
| `picture` | `string \| null` | `null` | The address of its picture. |
| `size` | `number` | `30` | Its side, in pixels. |
| `radius` | `number` | `10` | Its corners. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center">
  <gbt-logo-tile initials="A" color="#b0452a" />
  <gbt-logo-tile initials="RL" color="#2a6b4f" size="48" radius="14" />
</div>
```

## Accessibility

Decorative: its name is written beside it, or names the button it is in.
