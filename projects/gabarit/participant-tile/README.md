# ParticipantTile

Someone in a call: their camera or their photo, their name, what is cut, a green edge when they speak.

**Selector**: `gbt-participant-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Who it is. |
| `states` | `readonly string[]` | `[]` | Before the name: the microphone cut, the headphones off. |
| `said` | `string` | `''` | The same in words, for a screen reader: "microphone off". |
| `speaking` | `boolean` | `false` | They speak. |
| `sharing` | `boolean` | `false` | They share their screen. |
| `compact` | `boolean` | `false` | In a strip: smaller. |

## Example

```html
<div style="display:grid;grid-template-columns:repeat(2,190px);gap:10px;padding:10px;background:#0e0d0c">
  <gbt-participant-tile name="Marie" speaking><gbt-avatar name="Marie Curie" size="lg" /></gbt-participant-tile>
  <gbt-participant-tile name="Hugo" [states]="['mic-off']" said="microphone off"><gbt-avatar name="Hugo Petit" size="lg" /></gbt-participant-tile>
  <gbt-participant-tile name="Camille with a long name" sharing><gbt-avatar name="Camille Roy" size="lg" /></gbt-participant-tile>
  <gbt-participant-tile name="Noa" compact style="width:96px"><gbt-avatar name="Noa" size="sm" /></gbt-participant-tile>
</div>
```

## Accessibility

Put their `video` inside. The green edge does not pulse; what is cut is said in words (`said`).
