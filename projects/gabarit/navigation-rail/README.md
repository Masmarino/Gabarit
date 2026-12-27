# NavigationRail

The rail at the left of a window: the brand, the pages, its small buttons at the foot. It stands on the ground.

## `gbt-navigation-rail`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `'Main'` | What the rail is, for a screen reader. |

## `button[gbtRailItem], a[gbtRailItem]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | The page's icon. |
| `current` | `boolean` | `false` | The open page. |
| `count` | `number` | `0` | How many things wait in it. |
| `countLabel` | `string` | `'unread'` | After their number, for a screen reader. |

## `button[gbtRailButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `on` | `boolean \| null` | `null` | A setting one turns on: whether it is on; without it, a plain button. |
| `large` | `boolean` | `false` | Alone at the foot, 44 pixels. |
| `busy` | `boolean` | `false` | A dot: it is at work. |

## `button[gbtRailSearch]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it opens, for a screen reader. |
| `shortcut` | `string` | `required` | The shortcut, as it is written. |
| `keys` | `string \| null` | `null` | The same for a screen reader ("Meta+K"). |

## Example

```html
<gbt-navigation-rail style="height:380px">
  <gbt-disc brand size="36">G</gbt-disc>
  <button gbtRailSearch type="button" title="Search" shortcut="⌘K" keys="Meta+K"></button>
  <button gbtRailItem type="button" icon="message-circle" [current]="true">Messages</button>
  <button gbtRailItem type="button" icon="users" [count]="3">Groups</button>
  <button gbtRailItem type="button" icon="calendar">Calendar</button>
  <button foot gbtRailButton type="button" icon="mic" aria-label="Voice" [on]="true" [busy]="true"></button>
  <button foot gbtRailButton type="button" icon="bell" aria-label="Notifications"></button>
  <button foot gbtRailButton type="button" icon="settings" aria-label="Settings" [large]="true"></button>
</gbt-navigation-rail>
```

## Accessibility

The rail is a navigation landmark, its items native buttons or links; in a low window the pages scroll, the foot stays.
