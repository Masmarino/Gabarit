# DropLine

Where what one drags in a column will land: a ring and a line across it.

**Selector**: `gbt-drop-line`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `at` | `'above' \| 'below'` | `'above'` | The edge of the row (`position: relative`) where what is dragged will land. |

## Example

```html
<div style="position:relative;padding:.75rem;width:240px">General<gbt-drop-line at="below" /></div>
```

## Accessibility

Decorative: tell the new place in a live region when the drop is done.
