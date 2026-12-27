# FloatingPill

A pill over a list that takes one where something is new, a button full of its colour in a bar, the way back.

## `button[gbtFloatingPill]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'arrow-down'` | Before the words. |

## `button[gbtBarPill], a[gbtBarPill]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Before the words. |
| `color` | `string \| null` | `null` | Its ground, dark enough for white text; the accent without it. |
| `large` | `boolean` | `false` | Beside other large controls. |

## `button[gbtBackButton], a[gbtBackButton]`

## Example

```html
<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
  <button gbtFloatingPill type="button">New messages</button>
  <button gbtBarPill type="button" icon="download">Update</button>
  <button gbtBarPill type="button" icon="phone" color="#1f6b45" [large]="true">Join</button>
  <button gbtBackButton type="button">Music</button>
</div>
```
