# VoiceOverlayRow

Who is in a voice channel, over a game: each name on its own dark ground, legible on anything.

**Selector**: `gbt-voice-overlay-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Who it is. |
| `speaking` | `boolean` | `false` | They speak. |
| `muted` | `boolean` | `false` | Their microphone is off. |
| `mutedLabel` | `string` | `'muted'` | Said by a screen reader when it is. |

## Example

```html
<div style="padding:1rem;background:#5a6b7a;width:200px">
  <gbt-voice-overlay-row name="Ada" [speaking]="true"><gbt-avatar name="Ada" size="sm" /></gbt-voice-overlay-row>
  <gbt-voice-overlay-row name="Sam" [muted]="true"><gbt-avatar name="Sam" size="sm" /></gbt-voice-overlay-row>
</div>
```
