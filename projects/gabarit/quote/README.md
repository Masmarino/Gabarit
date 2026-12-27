# Quote

What a message answers: a bar, who said it, what they said, in two lines at most. It takes the ink of the bubble it is in.

**Selector**: `gbt-quote, button[gbtQuote]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `author` | `string` | `required` | Who said it. |

## Example

```html
<div style="display:grid;gap:8px;width:300px">
  <gbt-chat-bubble><button gbtQuote type="button" author="Camille">See you there at noon, in front of the station</button> I will be there.</gbt-chat-bubble>
  <gbt-chat-bubble side="mine"><gbt-quote author="Camille">See you there</gbt-quote> So will I.</gbt-chat-bubble>
</div>
```

## Accessibility

Use it on a `button` when a click goes to the message quoted.
