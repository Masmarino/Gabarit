# TypingDots

The three dots of someone typing.

**Selector**: `gbt-typing-dots`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What a screen reader says. |
| `bubble` | `boolean` | `false` | In a bubble: grey, a little larger. |

## Example

```html
<div style="display:flex;gap:2rem">
  <gbt-typing-dots label="Marie is typing" />
  <gbt-typing-dots label="Sam is typing" [bubble]="true" />
</div>
```

## Accessibility

`role="status"` with `label`; still when motion is reduced.
