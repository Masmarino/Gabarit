# Composer

Where one writes a message: the field between its buttons, and what stands above it (what one answers, the files to send, a notice) or in its place.

## `gbt-composer`

## `gbt-composer-context`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Whom one answers, what one changes. |
| `icon` | `string` | `'reply'` | Before it. |
| `cancelLabel` | `string` | `'Cancel'` | The cross's name. |
| `(cancelled)` | `void` |  | It is set aside. |

## `gbt-attachment`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The file's name. |
| `size` | `string` | `''` | Its size. |
| `icon` | `string` | `'file'` | Its kind's icon. |
| `picture` | `string \| null` | `null` | A picture's thumbnail, in place of its name. |
| `removeLabel` | `string` | `'Remove'` | The cross's name. |
| `(removed)` | `void` |  | It is taken away. |

## `gbt-composer-hint`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'info'` | Before the words. |
| `error` | `boolean` | `false` | A refusal: in red, said at once by a screen reader. |

## `gbt-composer-closed`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before the words. |

## `gbt-composer-gate`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What to accept. |
| `detail` | `string` | `''` | Why. |
| `icon` | `string` | `'shield-check'` | Before them. |
| `body` | `string` | `''` | A long text, that scrolls. |

## Example

```html
<div style="display:grid;gap:14px;width:420px">
  <div>
    <gbt-composer-context title="Answer to Camille">See you there at noon</gbt-composer-context>
    <div style="display:flex;gap:6px;padding:0 14px 6px"><gbt-attachment name="Quote.pdf" size="120 KB" /></div>
    <gbt-composer-hint icon="clock" [error]="true">Wait 5 seconds before the next message</gbt-composer-hint>
    <gbt-composer>
      <button before gbtGlassButton type="button" icon="plus" aria-label="Join a file" size="40"></button>
      <textarea rows="1" placeholder="Message" aria-label="Message"></textarea>
      <button after gbtGlassButton type="button" icon="mic" aria-label="Voice message" size="40"></button>
    </gbt-composer>
  </div>
  <gbt-composer-closed icon="lock">Only the moderators write here</gbt-composer-closed>
  <gbt-composer-gate title="Read the rules" detail="Before writing here" body="Be kind."><gbt-button size="small" text="I accept" /></gbt-composer-gate>
</div>
```

## Accessibility

The field is a native `textarea` of the application, that names it; the keys (Enter to send) are the application's.
