# ChatLine

A line of a talk with an assistant: what one asked, what it answered, a notice between the two.

**Selector**: `gbt-chat-line`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `side` | `'asked' \| 'answered' \| 'notice'` | `'answered'` | What one asked, what the assistant answered, or a notice between the two. |

## Example

```html
<div style="display:grid;gap:8px;width:380px">
  <gbt-chat-line side="asked">What do I have tomorrow?</gbt-chat-line>
  <gbt-chat-line>Two appointments: the dentist at 9, the train at 17:12.</gbt-chat-line>
  <gbt-chat-line side="notice">Added to your notes</gbt-chat-line>
</div>
```
