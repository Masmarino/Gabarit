# SearchField

A field in a capsule of glass: its icon, its text, a cross that empties it, and what is put at its end. `gbt-search-bar` is the one that proposes results

**Selector**: `gbt-search-field`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it searches, for a screen reader. |
| `placeholder` | `string` | `''` | Written in it while it is empty. |
| `value (two-way)` | `string` | `''` | Its text. |
| `icon` | `string \| null` | `'search'` | Its icon: `plus` for a field that adds, `sparkles` for one that asks. |
| `size` | `'small' \| 'medium' \| 'large'` | `'medium'` | 26, 36 or 44 pixels high: in a small panel, in a column, for a whole page. |
| `clearLabel` | `string` | `'Clear'` | The name of its cross. |

## Example

```html
<div style="display:grid;gap:10px;width:300px">
  <gbt-search-field label="Search the messages" placeholder="Search" size="large" />
  <gbt-search-field label="Search the notes" value="holidays" />
  <gbt-search-field label="Add an item" placeholder="Add an item" icon="plus" size="small" />
</div>
```

## Accessibility

A native search field, always named.
