# ContentGate

What stands before something: a warning to accept, a word of welcome.

## `gbt-content-gate`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `mark` | `string` | `required` | In its disc: "18+". |
| `title` | `string` | `required` | What it warns of. |
| `message` | `string` | `''` | Why. |

## `gbt-welcome-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'smile'` | Before the words. |
| `title` | `string` | `required` | "Welcome". |
| `message` | `string` | `''` | The word of welcome. |

## Example

```html
<div style="width:440px">
  <gbt-welcome-card title="Welcome among the marmots" message="Say hello in the general channel."><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-welcome-card>
  <div style="position:relative;height:290px;margin-top:12px"><gbt-content-gate mark="18+" title="For adults" message="This channel may hold pictures that are not for everyone."><gbt-button size="small" text="Go in" /></gbt-content-gate></div>
</div>
```

## Accessibility

The gate covers its place, that is `position: relative`: do not draw what it hides, or make it `inert`, until it is accepted.
