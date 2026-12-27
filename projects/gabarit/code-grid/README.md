# CodeGrid

What one copies by hand or compares aloud: numbered words, groups of digits.

**Selector**: `gbt-code-grid`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `items` | `readonly string[]` | `required` | The words, or the groups of digits. |
| `label` | `string` | `required` | What they are, for a screen reader. |
| `numbered` | `boolean` | `false` | Words to copy in their order. |

## Example

```html
<div style="display:grid;gap:1rem;width:380px">
  <gbt-code-grid label="Recovery words" [numbered]="true" [items]="['anchor', 'bridge', 'candle', 'desert', 'engine', 'forest']" />
  <gbt-code-grid label="Safety number" [items]="['48213', '90417', '22860', '71935']" />
</div>
```
