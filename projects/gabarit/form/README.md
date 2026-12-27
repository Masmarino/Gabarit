# Form

A page of settings: its title large in the page, its sections as cards of glass, rows of a constant height, a sentence discreet below.

## `gbt-form`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `''` | The page's title, large in the page; none in a sheet. |
| `detail` | `string` | `''` | Under it. |

## `gbt-form-section`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `''` | Its title. |
| `icon` | `string \| null` | `null` | Before it, discreet. |
| `note` | `string` | `''` | Below its card: what it changes. |
| `separated` | `boolean` | `false` | A fine line between its rows, that are only spaced otherwise. |

## `gbt-form-row`

## `button[gbtFormRowButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before its words. |
| `destructive` | `boolean` | `false` | It removes something: red, on the right. |

## `gbt-labeled-content`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it is; its value is its content. |

## Example

```html
<div style="width:400px">
  <gbt-form title="Notifications" detail="What reaches you, and when.">
    <gbt-form-section title="Sounds" icon="volume" note="Calls always ring.">
      <gbt-form-row><gbt-labeled-content title="Sound">Bell</gbt-labeled-content></gbt-form-row>
      <gbt-form-row><gbt-labeled-content title="Quiet hours">22:00 – 7:00</gbt-labeled-content></gbt-form-row>
      <button gbtFormRowButton type="button" icon="plus">Add a sound</button>
    </gbt-form-section>
    <gbt-form-section title="This device" separated>
      <gbt-form-row><gbt-labeled-content title="Name">Mac</gbt-labeled-content></gbt-form-row>
      <button gbtFormRowButton type="button" icon="trash-2" destructive>Remove this device</button>
    </gbt-form-section>
  </gbt-form>
</div>
```

## Accessibility

Titles are real headings. A control in a row keeps its own label.
