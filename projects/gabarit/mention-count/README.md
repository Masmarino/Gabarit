# MentionCount

The red count of what waits for one: mentions, private messages. A new number makes it jump.

**Selector**: `gbt-mention-count`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `count` | `number` | `required` | How many wait; nothing is drawn at 0. |
| `accent` | `boolean` | `false` | In the accent: a total, less pressing than a mention. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-mention-count [count]="4" />
  <gbt-mention-count [count]="120" />
  <gbt-mention-count [count]="12" [accent]="true" />
</div>
```

## Accessibility

Hidden from screen readers: the row it is in says the count ("General, 4 mentions").
