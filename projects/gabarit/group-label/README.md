# GroupLabel

The small title over some rows of a list or of a panel.

**Selector**: `gbt-group-label`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `quiet` | `boolean` | `false` | More discreet. |

## Example

```html
<gbt-group-label id="members">Members</gbt-group-label>
<ul aria-labelledby="members"><li>Marie</li></ul>
<gbt-group-label [quiet]="true">Offline</gbt-group-label>
```

## Accessibility

Give it an `id` and point the list at it with `aria-labelledby`.
