# InsetList

Rows gathered without lines, two pixels apart: the row under the pointer veiled, the chosen one on thick glass.

## `gbt-inset-list`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What the list holds, for a screen reader. |

## `button[gbtInsetRow], a[gbtInsetRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `current` | `boolean` | `false` | The chosen one. |

## Example

```html
<gbt-inset-list label="People" style="width:280px">
  <button gbtInsetRow type="button" [current]="true"><gbt-avatar name="Marie Curie" /> Marie</button>
  <button gbtInsetRow type="button"><gbt-avatar name="Hugo Petit" /> Hugo</button>
</gbt-inset-list>
```
