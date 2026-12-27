# ProfileCard

The card of a person: their banner, their picture, what they say of themselves, and a field to write to them.

## `gbt-profile-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | Whose it is, for a screen reader. |
| `tint` | `string \| null` | `null` | Their colour: the banner, and a trace of it on the card. |
| `banner` | `string \| null` | `null` | Their banner's address. |
| `themed` | `boolean` | `false` | Two colours of their own, under a veil that keeps the texts legible. |
| `tintEnd` | `string \| null` | `null` | The second colour, at the bottom. |

## `gbt-profile-section`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it names: "Notes", "Roles". |
| `card` | `boolean` | `false` | Its content in a card of its own. |

## `gbt-profile-reply`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `placeholder` | `string` | `required` | "Message @marie". |
| `value (two-way)` | `string` | `''` | What is written. |
| `sendLabel` | `string` | `'Send'` | The button's name. |
| `(sent)` | `string` |  | It leaves. |

## Example

```html
<div style="display:flex;gap:16px">
  <gbt-profile-card label="Marie" tint="#3a6b8a">
    <button menu gbtMediaButton type="button" icon="ellipsis" aria-label="More"></button>
    <gbt-avatar picture name="Marie Curie" size="lg" />
    <strong>Marie Curie</strong>
    <gbt-profile-section title="About">Walks, mountains, chemistry.</gbt-profile-section>
    <gbt-profile-section title="Member since" [card]="true">3 March 2026</gbt-profile-section>
    <gbt-profile-reply placeholder="Message @marie" value="Hello" />
  </gbt-profile-card>
  <gbt-profile-card label="Hugo" tint="#7a3b9a" tintEnd="#1f7a6a" [themed]="true">
    <gbt-avatar picture name="Hugo Petit" size="lg" />
    <strong>Hugo Petit</strong>
    <gbt-profile-reply placeholder="Message @hugo" />
  </gbt-profile-card>
</div>
```

## Accessibility

Lay it in a `gbt-popover`. Its colours are theirs: the texts stay those of the theme, on a veil.
