# CardRow

One thing in a card of its own: a task, an appointment, a document. Its actions show on hover, with the focus, always on a touch screen.

**Selector**: `gbt-card-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The thing's name. |
| `note` | `string` | `''` | Under the details, a last discreet line. |
| `strong` | `boolean` | `false` | Its title stands out. |
| `done` | `boolean` | `false` | Done: struck through, faded. |

## Example

```html
<div style="display:grid;gap:8px;width:380px">
  <gbt-card-row title="Call the plumber" note="Kitchen"><gbt-check-circle leading label="Call the plumber" /><span details>Today · 14:00</span><button actions gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button></gbt-card-row>
  <gbt-card-row title="Water the plants" [done]="true"><gbt-check-circle leading label="Water the plants" [checked]="true" /></gbt-card-row>
</div>
```
