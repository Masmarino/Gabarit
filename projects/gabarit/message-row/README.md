# MessageRow

A message in a conversation without bubbles: the avatar, the name and the time, the text.

**Selector**: `gbt-message-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `author` | `string` | `required` | Who wrote it. |
| `time` | `string` | `''` | When. |
| `grouped` | `boolean` | `false` | It follows one of the same person: no name nor avatar (a screen reader still hears them). |

## Example

```html
<div style="width:400px">
  <gbt-message-row author="Marie" time="10:42"><gbt-avatar avatar name="Marie Curie" /> The refuge is booked.</gbt-message-row>
  <gbt-message-row author="Marie" time="10:43" [grouped]="true">See you on Saturday.</gbt-message-row>
</div>
```
