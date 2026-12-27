# MenuRow

A row that opens a page: its icon, its name, its value and the chevron.

**Selector**: `button[gbtMenuRow], a[gbtMenuRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before its name. |
| `value` | `string` | `''` | Its value, discreet, before the chevron. |

## Example

```html
<gbt-panel heading="Settings" style="display:block;width:320px">
  <button gbtMenuRow type="button" icon="bell" value="On">Notifications</button>
  <button gbtMenuRow type="button" icon="lock">Privacy</button>
</gbt-panel>
```
