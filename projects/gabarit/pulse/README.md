# SpeakingRing

Rings around a picture: who is speaking, what is ringing. Laid over their parent (`position: relative`).

## `gbt-speaking-ring`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string` | `'var(--color-success-vivid-base)'` | Any CSS colour. |

## `gbt-pulse-rings`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string` | `'var(--accent)'` | Any CSS colour. |
| `count` | `number` | `2` | How many waves follow one another. |

## Example

```html
<div style="display:flex;gap:4rem;padding:2rem">
  <span style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"><gbt-speaking-ring /></span>
  <span style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"><gbt-pulse-rings /></span>
</div>
```

## Accessibility

Decorative; nothing moves when motion is reduced. Say in the text who speaks.
