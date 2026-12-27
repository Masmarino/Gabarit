# Strip

A strip across a page or a sheet, with a hairline that parts it from what follows or comes before.

**Selector**: `gbt-strip`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `line` | `'below' \| 'above'` | `'below'` | Where its hairline is: under it (a head), over it (a foot). |

## Example

```html
<div style="width:320px">
  <gbt-strip style="padding:10px 14px">To: Marie, Hugo</gbt-strip>
  <gbt-strip line="above" style="padding:10px 14px;margin-top:40px">2 files, 3 MB</gbt-strip>
</div>
```
