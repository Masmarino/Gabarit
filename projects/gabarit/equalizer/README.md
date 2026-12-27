# Equalizer

Three bars that dance while something plays.

**Selector**: `gbt-equalizer`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string` | `'var(--accent)'` | Any CSS colour. |
| `paused` | `boolean` | `false` | Paused: the bars stand still. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-equalizer />
  <gbt-equalizer color="var(--color-success-vivid-base)" [paused]="true" />
</div>
```

## Accessibility

Decorative; still when motion is reduced.
