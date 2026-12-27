# PickerTabs

The parts of a picker of emojis, stickers and pictures: its tabs, a rail of sections, cells that grow under the pointer, a foot that shows the one in hand.

## `gbt-picker-tabs`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What they choose between, for a screen reader. |
| `tabs` | `readonly { id: string; label: string; icon: string }[]` | `required` | The tabs. |
| `chosen (two-way)` | `string` | `required` | The open one. |
| `look` | `'tabs' \| 'pills'` | `'tabs'` | Tabs under a lens, or full pills to choose a list. |

## `button[gbtPickerRailItem]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `seen` | `boolean` | `false` | Its section is in view. |

## `gbt-picker-section`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `icon` | `string \| null` | `null` | Before it, or a picture of 18 pixels (`lead`). |
| `count` | `number \| null` | `null` | How many it holds. |

## `button[gbtPickerCell]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `chosen` | `boolean` | `false` | The keyboard is on it. |
| `picture` | `boolean` | `false` | A picture that fills it, rather than an emoji. |

## `gbt-picker-empty`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'search'` | In its disc. |
| `title` | `string` | `required` | Why there is nothing. |
| `detail` | `string` | `''` | What to do. |

## `gbt-picker-foot`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `''` | The one in hand. |
| `from` | `string` | `''` | Where it is from, or what the keyboard does. |
| `aside` | `string` | `''` | At the end: a shortcut, who the pictures come from. |

## Example

```html
<div style="display:grid;gap:10px;width:360px">
  <gbt-picker-tabs label="What to send" [tabs]="[{ id: 'emoji', label: 'Emojis', icon: 'smile' }, { id: 'sticker', label: 'Stickers', icon: 'star' }, { id: 'gif', label: 'GIFs', icon: 'image' }]" chosen="emoji" />
  <gbt-picker-tabs label="Which pictures" look="pills" [tabs]="[{ id: 'now', label: 'Trending', icon: 'activity' }, { id: 'mine', label: 'Favourites', icon: 'star' }]" chosen="now" />
  <div style="display:flex;gap:4px"><button gbtPickerRailItem type="button" aria-label="Faces" seen>😀</button><button gbtPickerRailItem type="button" aria-label="Animals">🐻</button></div>
  <gbt-picker-section title="Faces" icon="smile" [count]="3" />
  <div><button gbtPickerCell type="button" aria-label="Smile">😀</button><button gbtPickerCell type="button" aria-label="Laugh" chosen>😂</button><button gbtPickerCell type="button" aria-label="Wink">😉</button></div>
  <gbt-picker-empty title="No emoji found" detail="Try another word." />
  <gbt-picker-foot name="Laugh" from="Emojis" aside="⌘E"><span aria-hidden="true">😂</span></gbt-picker-foot>
</div>
```

## Accessibility

Each cell is a button named by its picture. The tabs are a native choice: the arrows go from one to the next.
