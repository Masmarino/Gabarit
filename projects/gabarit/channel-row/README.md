# ChannelRow

A channel in the column of its community, and who is in a voice channel.

## `button[gbtChannelRow], a[gbtChannelRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The channel's name. |
| `icon` | `string` | `'hash'` | Its kind. |
| `selected` | `boolean` | `false` | The open one. |
| `news` | `boolean` | `false` | Something new in it: its name is strong. |
| `faded` | `boolean` | `false` | Muted, away. |

## `gbt-voice-presence-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Who is there. |
| `speaking` | `boolean` | `false` | They speak. |
| `live` | `boolean` | `false` | Their camera or their screen is shown. |
| `muted` | `boolean` | `false` | Their microphone is off. |
| `mutedLabel` | `string` | `'muted'` | Said by a screen reader when it is. |

## Example

```html
<div style="width:240px">
  <button gbtChannelRow type="button" title="general" [selected]="true"></button>
  <button gbtChannelRow type="button" title="photos" [news]="true"><gbt-mention-count [count]="3" /></button>
  <button gbtChannelRow type="button" title="archives" [faded]="true"></button>
  <button gbtChannelRow type="button" title="Lounge" icon="volume"></button>
  <gbt-voice-presence-row name="Marie" [speaking]="true" [live]="true"><gbt-avatar name="Marie Curie" size="sm" /></gbt-voice-presence-row>
  <gbt-voice-presence-row name="Sam" [muted]="true"><gbt-avatar name="Sam" size="sm" /></gbt-voice-presence-row>
</div>
```

## Accessibility

Native buttons or links; the open one is `aria-current`. Say "something new" in the name if the application counts nothing.
