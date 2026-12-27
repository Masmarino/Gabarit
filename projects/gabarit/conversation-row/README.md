# ConversationRow

A conversation in its list, and pinned above it as a tile.

## `button[gbtConversationRow], a[gbtConversationRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The person, or the group. |
| `time` | `string` | `''` | When its last message came. |
| `preview` | `string` | `''` | Its last message, on one line. |
| `typing` | `string` | `''` | Who is writing, in place of the preview. |
| `unread` | `number` | `0` | How many messages wait. |
| `unreadLabel` | `string` | `'unread'` | After their number, for a screen reader. |
| `muted` | `boolean` | `false` | It makes no sound. |
| `mutedLabel` | `string` | `'muted'` | Said by a screen reader when it does not. |
| `selected` | `boolean` | `false` | The open one. |

## `button[gbtConversationTile], a[gbtConversationTile]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The person, or the group. |
| `unread` | `boolean` | `false` | Something waits in it. |
| `unreadLabel` | `string` | `'unread'` | Said by a screen reader when it does. |
| `selected` | `boolean` | `false` | The open one. |

## Example

```html
<div style="width:320px">
  <div style="display:flex;gap:4px">
    <button gbtConversationTile type="button" title="Marie" [unread]="true"><gbt-avatar name="Marie Curie" size="lg" /></button>
    <button gbtConversationTile type="button" title="The mountain weekend" [selected]="true"><gbt-avatar name="The Mountain" size="lg" /></button>
  </div>
  <button gbtConversationRow type="button" title="Camille" time="10:42" preview="See you there at noon, in front of the station" [selected]="true"><gbt-avatar name="Camille Roy" /></button>
  <button gbtConversationRow type="button" title="Hugo" time="09:00" typing="is typing…" [unread]="2"><gbt-avatar name="Hugo Petit" /></button>
  <button gbtConversationRow type="button" title="Karim" time="Monday" preview="Take your time!" [muted]="true"><gbt-avatar name="Karim Ali" /></button>
</div>
```

## Accessibility

Native buttons or links; the open one is `aria-current`, the unread count and the mute are said in words.
