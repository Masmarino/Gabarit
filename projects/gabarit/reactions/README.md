# ReactionCluster

The reactions hung on a message, the bar of the quick ones, and who reacted.

## `button[gbtReactions]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `reactions` | `readonly Reaction[]` | `required` | The reactions, the first in front. |
| `mine` | `boolean` | `false` | On a message of mine: hung to the left. |

## `gbt-reaction-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `emojis` | `readonly { emoji: string; label: string }[]` | `required` | The quick reactions, each with its name. |
| `chosen` | `string \| null` | `null` | Mine, if there is one. |
| `label` | `string` | `'Reactions'` | What the bar is, for a screen reader. |
| `(choose)` | `string` |  | One is clicked. |

## `gbt-reaction-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Who reacted. |
| `emoji` | `string` | `required` | Their reaction. |
| `detail` | `string` | `''` | Under the name. |

## Example

```html
<div style="display:grid;gap:36px;width:360px;padding-top:20px">
  <gbt-chat-bubble style="position:relative">The sunrise this morning<button gbtReactions type="button" aria-label="Reactions: heart, laugh" [reactions]="[{ emoji: '😍', mine: true }, { emoji: '😂' }]"></button></gbt-chat-bubble>
  <gbt-chat-bubble side="mine" style="position:relative;justify-self:end">I arrive at 9:12<button gbtReactions type="button" aria-label="Reactions: pig" [mine]="true" [reactions]="[{ emoji: '🐷' }]"></button></gbt-chat-bubble>
  <gbt-reaction-bar chosen="👍" [emojis]="[{ emoji: '❤️', label: 'Heart' }, { emoji: '👍', label: 'Thumb up' }, { emoji: '😂', label: 'Laugh' }]" />
  <gbt-reaction-row name="Marie" detail="10:42" emoji="😍" />
</div>
```

## Accessibility

Give the cluster an `aria-label` that names the reactions; the bubble it hangs on is `position: relative`.
