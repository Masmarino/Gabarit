# ColorSwatch

A round of colour one chooses among others, or none of them.

**Selector**: `gbt-color-swatch`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | The colour's name, for a screen reader. |
| `color` | `string \| null` | `null` | Any CSS colour; `null` is "no colour". |
| `size` | `number` | `16` | Its round's diameter; the ring of the chosen one is around it. |
| `selected` | `boolean` | `false` | The chosen one: it wears the ring. |
| `tight` | `boolean` | `false` | The ring touches the colour, within its size. |
| `check` | `boolean` | `false` | The chosen one is ticked too. |
| `(choose)` | `void` |  | It is clicked. |

## Example

```html
<div style="display:flex;gap:.5rem;align-items:center">
  <gbt-color-swatch label="No colour" />
  <gbt-color-swatch label="Rust" color="#c2502d" [selected]="true" />
  <gbt-color-swatch label="Green" color="#2f7d5b" />
  <gbt-color-swatch label="Indigo" color="#4c5bd4" size="28" [tight]="true" [check]="true" [selected]="true" />
</div>
```

## Accessibility

A toggle button (`aria-pressed`) named by `label`; put a set of them in an element with `role="group"` and a name.
