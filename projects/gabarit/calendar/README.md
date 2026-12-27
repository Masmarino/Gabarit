# TimeGrid

A calendar: the hours of a day or of a week, the days of a month, a list. The switch between them is `gbt-segmented-control`

## `gbt-time-grid`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it shows, for a screen reader. |
| `days` | `readonly TimeGridDay[]` | `required` | Its days, one or several, with their events. |
| `allDayLabel` | `string` | `'all day'` | Before the events of a whole day. |
| `hourLabel` | `(hour: number) => string` | `(hour) => `${hour}:00`` | How an hour is written. |
| `now` | `number \| null` | `null` | The hour it is (14.5 for half past two), when one of the days is today. |
| `from` | `number` | `8` | The hour at the top when it opens. |
| `(opened)` | `string` |  | One opens an event. |
| `(dayOpened)` | `string` |  | One opens a day. |

## `gbt-month-grid`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `names` | `readonly string[]` | `required` | The names of the seven days. |
| `days` | `readonly MonthGridDay[]` | `required` | The days of its weeks, seven by seven. |
| `(opened)` | `string` |  | One opens an event. |
| `(dayOpened)` | `string` |  | One opens a day. |

## `button[gbtCalendarEvent]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it is. |
| `time` | `string` | `''` | When, on its second line. |
| `color` | `string \| null` | `null` | The colour of its calendar; the accent without. |

## `button[gbtAgendaRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it is. |
| `time` | `string` | `required` | When. |
| `place` | `string` | `''` | Where. |
| `color` | `string \| null` | `null` | The colour of its calendar; the accent without. |

## Example

```html
<div style="display:grid;gap:16px;width:420px">
  <gbt-time-grid style="height:280px" label="Hours of the week" [now]="10.4" [from]="8" [days]="[
    { id: 'mon', name: 'MON', number: '3', label: 'Monday 3 March', events: [{ id: 'a', title: 'Dentist', time: '9:00', from: 9, to: 10, color: '#2f8f6f' }] },
    { id: 'tue', name: 'TUE', number: '4', label: 'Tuesday 4 March', today: true, allDay: [{ id: 'b', title: 'Holidays', color: '#4b6dc8' }], events: [{ id: 'c', title: 'Team', time: '9:30', from: 9.5, to: 11.5 }, { id: 'd', title: 'Call', time: '10:30', from: 10.5, to: 12, color: '#7a4e9c' }] }
  ]" />
  <div>
    <button gbtAgendaRow type="button" title="Team lunch" time="12:30 – 14:00" place="Café des Arts" color="#2f8f6f"></button>
    <button gbtAgendaRow type="button" title="Call Marie" time="18:00"></button>
  </div>
</div>
```

## Accessibility

Each day and each event is a button; give the whole date in `label`, the short one is only seen. The hours take the keyboard to scroll.
