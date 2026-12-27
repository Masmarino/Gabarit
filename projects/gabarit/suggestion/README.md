# Idea

What an assistant offers: an idea to ask it, something to do of a message, a card with its proposal, an agreement it waits for. Nothing is done before one says so.

## `button[gbtIdea]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `look` | `'card' \| 'row' \| 'pill'` | `'card'` | Alone in its frame, in a list, or short beside others above the field. |
| `icon` | `string` | `'sparkles'` | Before the words. |

## `gbt-suggestion`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it offers to do. |
| `detail` | `string` | `''` | Of what. |
| `icon` | `string` | `'sparkles'` | Before the words. |
| `warning` | `string` | `''` | What to know before accepting. |
| `done` | `boolean` | `false` | Done: a full tick, no longer clicked. |
| `dismissLabel` | `string` | `'Dismiss'` | The cross's name; empty: no cross. |
| `undoLabel` | `string` | `''` | The word that takes back what was done; empty: none. |
| `(accept)` | `void` |  | Yes. |
| `(dismiss)` | `void` |  | Set aside. |
| `(undo)` | `void` |  | Taken back. |

## `gbt-suggestion-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What is proposed. |
| `icon` | `string` | `'sparkles'` | Before the title. |

## `button[gbtSuggestionItem]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it is. |
| `detail` | `string` | `''` | Under it. |
| `icon` | `string \| null` | `null` | Before it. |
| `accepted` | `boolean` | `false` | Already taken: a tick. |

## `gbt-approval-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `question` | `string` | `required` | What it asks before it acts. |

## Example

```html
<div style="display:grid;gap:12px;width:360px;justify-items:start">
  <button gbtIdea type="button">Plan my week</button>
  <button gbtIdea type="button" look="pill" icon="calendar">What do I have tomorrow?</button>
  <button gbtIdea type="button" look="row" icon="clock">Remind me of something</button>
  <gbt-suggestion title="Add to the calendar" detail="Train · tomorrow 9:12" icon="calendar" warning="Dentist at the same time" />
  <gbt-suggestion title="Added" detail="Train · tomorrow 9:12" [done]="true" undoLabel="Undo" />
  <gbt-suggestion-card title="Three things to do" style="width:100%;box-sizing:border-box">
    <button gbtSuggestionItem type="button" title="Book the refuge" detail="Before Friday"></button>
    <button gbtSuggestionItem type="button" title="Buy the tickets" [accepted]="true"></button>
  </gbt-suggestion-card>
  <gbt-approval-card question="Delete the three old reminders?"><gbt-button size="small" text="Delete" /><gbt-button size="small" variant="secondary" text="Keep" /></gbt-approval-card>
</div>
```
