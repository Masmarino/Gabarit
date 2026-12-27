# SectionHeader

The title of a part of a page, its counts beside it, its button at the right; and the bar that takes its place while one chooses several things.

## `gbt-section-header`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The part's title. |

## `gbt-selection-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | "3 selected". |

## Example

```html
<div style="display:grid;gap:12px;width:420px">
  <gbt-section-header title="Reminders"><span counts>3 to do</span><button gbtMediaButton type="button" icon="plus" aria-label="Add a reminder"></button></gbt-section-header>
  <gbt-selection-bar label="3 selected"><button gbtMediaButton type="button" icon="check" aria-label="Tick"></button><button gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button></gbt-selection-bar>
</div>
```
