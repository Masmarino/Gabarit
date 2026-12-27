# SearchResult

What a search finds: who, where, when, and the words it found; and the rows it offers while one types.

## `button[gbtSearchResult]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Who said it, or what it is. |
| `place` | `string` | `''` | Where. |
| `time` | `string` | `''` | When. |
| `excerpt` | `readonly { text: string; found?: boolean }[]` | `[]` | What it says, in pieces: the words that were searched are `found`. |

## `button[gbtSuggestionRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it proposes. |
| `detail` | `string` | `''` | Beside it, or under it (`stacked`). |
| `typed` | `string` | `''` | What to type, before the detail. |
| `stacked` | `boolean` | `false` | Its detail under its title. |
| `highlighted` | `boolean` | `false` | The one the arrows are on. |

## Example

```html
<div style="display:grid;gap:4px;width:360px">
  <button gbtSearchResult type="button" title="Marie" place="# general" time="Yesterday" [excerpt]="[{ text: 'We leave for the ' }, { text: 'holidays', found: true }, { text: ' on Friday evening, bring your boots.' }]"><gbt-avatar portrait name="Marie Curie" /></button>
  <button gbtSuggestionRow type="button" title="Hugo Petit" detail="hugo" highlighted><gbt-avatar name="Hugo Petit" size="sm" /></button>
  <button gbtSuggestionRow type="button" title="In a channel" typed="in:" detail="the name of a channel" stacked><gbt-icon name="hash" /></button>
</div>
```

## Accessibility

The words found are `mark` elements.
