# Soundboard

Short sounds played for everyone in a room, three to a row; the line that offers more.

## `gbt-soundboard`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it holds, for a screen reader. |
| `empty` | `string` | `''` | Said when there is no sound. |

## `button[gbtSoundTile]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The sound. |

## `gbt-sound-section`

## `button[gbtOffer]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'sparkles'` | Its icon. |

## Example

```html
<gbt-soundboard label="Sounds">
  <gbt-sound-section>Friends</gbt-sound-section>
  <button gbtSoundTile type="button" name="Applause">👏</button>
  <button gbtSoundTile type="button" name="Drum roll">🥁</button>
  <button gbtSoundTile type="button" name="A very long name of sound">🎺</button>
  <gbt-sound-section>Family</gbt-sound-section>
  <button gbtSoundTile type="button" name="Bell">🔔</button>
</gbt-soundboard>
<button gbtOffer type="button" style="width:288px;margin-top:8px">Use sounds from elsewhere</button>
```

## Accessibility

Each sound is a button named by its sound; its drawing is not read.
