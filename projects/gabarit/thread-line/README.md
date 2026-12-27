# ThreadLine

A line in the middle of a thread that is not a message: a call, and calling back.

**Selector**: `gbt-thread-line`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | What it is about. |
| `title` | `string` | `required` | What happened. |
| `detail` | `string` | `''` | When, for how long. |
| `failed` | `boolean` | `false` | Missed: in red. |

## Example

```html
<div style="display:grid;gap:8px;justify-items:center">
  <gbt-thread-line icon="phone" title="Audio call" detail="10:42 · 3 min" />
  <gbt-thread-line icon="phone" title="Missed call" detail="11:05" [failed]="true"><button gbtTextLink type="button" [strong]="true" [boxed]="true">Call back</button></gbt-thread-line>
</div>
```
