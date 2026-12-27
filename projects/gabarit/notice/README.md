# Notice

A line of notice within a page, a card or a column: an icon, a sentence, what one can do. `gbt-alert`, across a page, has a title

**Selector**: `gbt-notice`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Its icon. |
| `tone` | `'info' \| 'success' \| 'warning' \| 'error' \| null` | `null` | Its state; on hollow glass without. |
| `small` | `boolean` | `false` | For a narrow column. |
| `bare` | `boolean` | `false` | Without a ground, its text in the tone. |

## Example

```html
<div style="display:grid;gap:10px;width:340px">
  <gbt-notice icon="info">This session is open elsewhere.</gbt-notice>
  <gbt-notice tone="warning" icon="alert-triangle">The connection is slow.<gbt-button action size="small" variant="secondary" text="Try again" /></gbt-notice>
  <gbt-notice tone="error" icon="alert-circle" bare>The photo was not sent.</gbt-notice>
  <gbt-notice tone="success" icon="check-circle" small>Saved</gbt-notice>
</div>
```

## Accessibility

A `status`: read when it appears, without interrupting.
