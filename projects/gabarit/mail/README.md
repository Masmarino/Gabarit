# MailRow

Mail: a row of a list, one folded in its conversation, the sheet its author drew, who it goes to.

## `button[gbtMailRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `from` | `string` | `required` | Who wrote it. |
| `subject` | `string` | `required` | What about. |
| `excerpt` | `string` | `''` | Its first words. |
| `time` | `string` | `''` | When. |
| `unread` | `boolean` | `false` | Bolder, a dot on its avatar. |
| `unreadLabel` | `string` | `'unread'` | The dot in words, for a screen reader. |
| `starred` | `boolean` | `false` | From somebody who matters. |
| `count` | `number` | `1` | How many mails its conversation holds, shown from two on. |
| `folder` | `string` | `''` | Where it is, in a search. |
| `chosen` | `boolean` | `false` | The one that is open. |

## `button[gbtFoldedMail]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `from` | `string` | `required` | Who wrote it. |
| `excerpt` | `string` | `''` | Its first words. |
| `time` | `string` | `''` | When. |

## `gbt-mail-paper`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `ground` | `string \| null` | `null` | Its author's own ground; white, with margins, without. |

## `gbt-picture-place`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `width` | `number` | `200` | Its width, in pixels. |
| `height` | `number` | `120` | Its height, in pixels. |

## `gbt-address-token`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Who it goes to. |
| `address` | `string` | `''` | After the name, when they differ. |
| `valid` | `boolean` | `true` | It is an address; red otherwise. |
| `invalidLabel` | `string` | `'not an address'` | What is wrong, for a screen reader. |

## `gbt-header-line`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | "To", "Subject". |

## Example

```html
<div style="display:grid;gap:10px;width:360px">
  <button gbtMailRow type="button" from="Ada King" subject="Lunch on Friday" excerpt="See you at noon in front of the station, I have booked a table for four." time="10:12" unread starred [count]="3"><gbt-avatar portrait name="Ada King" /></button>
  <button gbtMailRow type="button" from="Paul Noir" subject="Your tickets" excerpt="They are joined to this mail." time="Yesterday" folder="Travel" chosen><gbt-avatar portrait name="Paul Noir" /></button>
  <button gbtFoldedMail type="button" from="Ada" excerpt="Noon suits me too, thank you!" time="9:58"><gbt-avatar name="Ada King" size="sm" /></button>
  <div>
    <gbt-header-line title="To"><gbt-address-token name="Ada" address="ada@example.org"><button gbtMediaButton type="button" icon="x" [size]="18" [iconSize]="10" aria-label="Remove Ada"></button></gbt-address-token><gbt-address-token name="hugo" [valid]="false" /></gbt-header-line>
  </div>
  <gbt-mail-paper><p>Hello,</p><blockquote>See you at noon?</blockquote><gbt-picture-place [width]="220" [height]="70">Picture blocked</gbt-picture-place></gbt-mail-paper>
</div>
```

## Accessibility

What a colour or a dot says is also said in words. The application cleans the mail before it lays it on its paper.
