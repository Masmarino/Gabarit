# DateTile

A day, as on a wall calendar: its name over its number.

**Selector**: `gbt-date-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `day` | `string` | `required` | The day's short name. |
| `number` | `string \| number` | `required` | Its number in the month. |
| `tint` | `string \| null` | `null` | Any CSS colour: a space's, a calendar's. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-date-tile day="FRI." number="14" />
  <gbt-date-tile day="SAT." number="15" tint="var(--color-success-text)" />
</div>
```
