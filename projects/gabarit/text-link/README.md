# TextLink

A few words one clicks, within a sentence or a line.

**Selector**: `button[gbtTextLink], a[gbtTextLink]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before the words. |
| `strong` | `boolean` | `false` | Heavier. |
| `boxed` | `boolean` | `false` | A veil under the pointer, in place of the underline. |

## Example

```html
<div style="display:flex;gap:1rem">
  <button gbtTextLink type="button">Retry</button>
  <button gbtTextLink type="button" icon="refresh-cw" [boxed]="true" [strong]="true">Refresh</button>
  <a gbtTextLink href="#help">Help</a>
</div>
```

## Accessibility

The native element keeps its role: a `button` for an action, an `a` for an address.
