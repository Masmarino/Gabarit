# ChatBubble

The bubble of a message, and what goes in one: a file, a voice message, a link.

## `gbt-chat-bubble`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `side` | `BubbleSide` | `'other'` | Mine, another's, or another's that names me. |
| `color` | `string \| null` | `null` | Mine: the conversation's own colour, dark enough for white text. |
| `last` | `boolean` | `false` | The last of its run: its corner towards who wrote it is tight. |
| `faded` | `boolean` | `false` | What is no longer there: "Message deleted". |

## `gbt-bubble-item`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | A file's name, a call. |
| `detail` | `string` | `''` | Its size, how long it lasted. |

## `gbt-voice-note`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `levels` | `readonly number[]` | `[]` | The sound's levels, from 0 to 1. |
| `count` | `number` | `32` | How many bars. |
| `progress` | `number` | `0` | How far it is played, from 0 to 1. |
| `time` | `string` | `''` | What is left, or how long it is. |
| `playing` | `boolean` | `false` | Whether it plays. |
| `playLabel` | `string` | `'Play'` | The button's name when it is stopped. |
| `pauseLabel` | `string` | `'Pause'` | The button's name while it plays. |
| `(pressed)` | `void` |  | The button is clicked. |

## `gbt-link-preview`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The page's title. |
| `summary` | `string` | `''` | Its summary. |
| `site` | `string` | `''` | Its site. |

## Example

```html
<div style="display:flex;flex-direction:column;gap:3px;width:360px">
  <gbt-chat-bubble>There is a room left, will you join us?</gbt-chat-bubble>
  <gbt-chat-bubble [last]="true"><gbt-voice-note time="0:12" [progress]="0.4" /></gbt-chat-bubble>
  <gbt-chat-bubble side="mine" style="align-self:end">I arrive by train at 9:12</gbt-chat-bubble>
  <gbt-chat-bubble side="mine" color="#2a6b4f" [last]="true" style="align-self:end"><gbt-bubble-item title="Tickets.pdf" detail="120 KB" /></gbt-chat-bubble>
  <gbt-chat-bubble side="named">@Marie, are you there?</gbt-chat-bubble>
  <gbt-chat-bubble><gbt-link-preview title="The refuge" summary="Open all winter." site="refuge.example" /></gbt-chat-bubble>
  <gbt-chat-bubble [faded]="true" [last]="true">Message deleted</gbt-chat-bubble>
</div>
```

## Accessibility

The bubble says nothing of who wrote it: write the name (visually hidden if need be) in the thread's row.
