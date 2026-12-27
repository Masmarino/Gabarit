# CheckCircle

The round of a thing to do: empty, or ticked. For a form, use `Checkbox`.

**Selector**: `gbt-check-circle`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What is to be done, for a screen reader. |
| `checked (two-way)` | `boolean` | `false` | Whether it is done. |
| `size` | `number` | `20` | Its diameter, in pixels. |
| `tint` | `string \| null` | `null` | Its colour (green when done, discreet otherwise). |
| `disabled` | `boolean` | `false` | Greyed out, out of reach. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-check-circle label="Call the plumber" />
  <gbt-check-circle label="Buy bread" [checked]="true" />
  <gbt-check-circle label="Water the plants" size="28" tint="var(--accent)" [checked]="true" />
</div>
```

## Accessibility

A native button with `role="checkbox"`; `label` names it.
