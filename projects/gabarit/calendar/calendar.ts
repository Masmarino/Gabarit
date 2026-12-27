import {
  afterNextRender,
  ChangeDetectionStrategy,
  Component,
  computed,
  ElementRef,
  inject,
  input,
  numberAttribute,
  output,
} from '@angular/core'

export interface GridEvent {
  id: string
  title: string
  color?: string
  time?: string
}

/** Hours are decimal: 9.5 is half past nine. */
export interface TimedEvent extends GridEvent {
  from: number
  to: number
}

/** `label`: the whole date, for a screen reader. */
export interface TimeGridDay {
  id: string
  name: string
  number: string
  label: string
  today?: boolean
  allDay?: readonly GridEvent[]
  events?: readonly TimedEvent[]
}

export interface MonthGridDay {
  id: string
  number: string
  label: string
  today?: boolean
  outside?: boolean
  events?: readonly GridEvent[]
  more?: string
}

/** Overlapping events cascade, each over the ones before, rather than share a width too small for a title. */
export function cascade(events: readonly TimedEvent[]) {
  const sorted = [...events].sort((a, b) => a.from - b.from || b.to - a.to)
  const groups: TimedEvent[][] = []
  let end = -1
  for (const event of sorted) {
    if (event.from < end) groups[groups.length - 1].push(event)
    else groups.push([event])
    end = Math.max(end, event.to)
  }
  return groups.flatMap((group) => {
    const width = group.length > 1 ? 200 / (group.length + 1) : 100
    const step = group.length > 1 ? (100 - width) / (group.length - 1) : 0
    return group.map((event, rank) => ({ ...event, left: rank * step, width }))
  })
}

@Component({
  selector: 'button[gbtCalendarEvent]',
  template: `
    <span class="gbt-calendar-event__title">{{ title() }}</span>
    @if (time()) {
      <span class="gbt-calendar-event__time">{{ time() }}</span>
    }
  `,
  styleUrl: './calendar-event.scss',
  host: { '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CalendarEvent {
  title = input.required<string>()
  time = input('')
  color = input<string | null>(null)
}

@Component({
  selector: 'gbt-time-grid',
  imports: [CalendarEvent],
  template: `
    <div class="gbt-time-grid__heads">
      <span class="gbt-time-grid__gutter"></span>
      @for (day of days(); track day.id) {
        <button
          type="button"
          class="gbt-time-grid__head"
          [attr.aria-label]="day.label"
          [attr.aria-current]="day.today ? 'date' : null"
          (click)="dayOpened.emit(day.id)"
        >
          <span>{{ day.name }}</span>
          <span class="gbt-time-grid__number">{{ day.number }}</span>
        </button>
      }
    </div>
    @if (whole()) {
      <div class="gbt-time-grid__whole">
        <span class="gbt-time-grid__gutter">{{ allDayLabel() }}</span>
        @for (day of days(); track day.id) {
          <div class="gbt-time-grid__all-day">
            @for (event of day.allDay ?? []; track event.id) {
              <button
                gbtCalendarEvent
                type="button"
                [title]="event.title"
                [color]="event.color ?? null"
                (click)="opened.emit(event.id)"
              ></button>
            }
          </div>
        }
      </div>
    }
    <div class="gbt-time-grid__hours" role="group" tabindex="0" [attr.aria-label]="label()">
      <div class="gbt-time-grid__gutter" aria-hidden="true">
        @for (hour of hours; track hour) {
          <span [style.top]="'calc(var(--hour) * ' + hour + ' - 8px)'">{{
            hourLabel()(hour)
          }}</span>
        }
      </div>
      @for (day of placed(); track day.id) {
        <div class="gbt-time-grid__day" role="group" [attr.aria-label]="day.label">
          @for (event of day.events; track event.id) {
            <button
              gbtCalendarEvent
              type="button"
              [title]="event.title"
              [time]="event.time ?? ''"
              [color]="event.color ?? null"
              [style.top]="'calc(var(--hour) * ' + event.from + ' + 1px)'"
              [style.height]="
                'max(22px, calc(var(--hour) * ' + (event.to - event.from) + ' - 2px))'
              "
              [style.left.%]="event.left"
              [style.width.%]="event.width"
              (click)="opened.emit(event.id)"
            ></button>
          }
          @if (now() !== null) {
            <span
              class="gbt-time-grid__now"
              [class.gbt-time-grid__now--today]="day.today"
              [style.top]="'calc(var(--hour) * ' + now() + ')'"
            ></span>
          }
        </div>
      }
    </div>
  `,
  styleUrl: './time-grid.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TimeGrid {
  label = input.required<string>()
  days = input.required<readonly TimeGridDay[]>()
  allDayLabel = input('all day')
  hourLabel = input<(hour: number) => string>((hour) => `${hour}:00`)
  /** A decimal hour (14.5 for half past two), when one of the days is today. */
  now = input<number | null>(null)
  from = input(8, { transform: numberAttribute })
  opened = output<string>()
  dayOpened = output<string>()

  protected readonly hours = Array.from({ length: 23 }, (_, i) => i + 1)
  protected readonly whole = computed(() => this.days().some((day) => day.allDay?.length))
  protected readonly placed = computed(() =>
    this.days().map((day) => ({ ...day, events: cascade(day.events ?? []) })),
  )
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef)

  constructor() {
    afterNextRender(() => {
      const hours = this.host.nativeElement.querySelector('.gbt-time-grid__hours')
      if (hours) hours.scrollTop = this.from() * 48
    })
  }
}

@Component({
  selector: 'gbt-month-grid',
  imports: [CalendarEvent],
  template: `
    <div class="gbt-month-grid__heads" aria-hidden="true">
      @for (name of names(); track $index) {
        <span>{{ name }}</span>
      }
    </div>
    <div class="gbt-month-grid__days">
      @for (day of days(); track day.id) {
        <div
          class="gbt-month-grid__day"
          role="group"
          [attr.aria-label]="day.label"
          [class.gbt-month-grid__day--outside]="day.outside"
        >
          <button
            type="button"
            class="gbt-month-grid__open"
            [attr.aria-label]="day.label"
            [attr.aria-current]="day.today ? 'date' : null"
            (click)="dayOpened.emit(day.id)"
          >
            <span class="gbt-month-grid__number">{{ day.number }}</span>
          </button>
          @for (event of day.events ?? []; track event.id) {
            <button
              gbtCalendarEvent
              type="button"
              [title]="event.title"
              [color]="event.color ?? null"
              (click)="opened.emit(event.id)"
            ></button>
          }
          @if (day.more) {
            <span class="gbt-month-grid__more">{{ day.more }}</span>
          }
        </div>
      }
    </div>
  `,
  styleUrl: './month-grid.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MonthGrid {
  names = input.required<readonly string[]>()
  days = input.required<readonly MonthGridDay[]>()
  opened = output<string>()
  dayOpened = output<string>()
}

@Component({
  selector: 'button[gbtAgendaRow]',
  template: `
    <span class="gbt-agenda-row__color"></span>
    <span class="gbt-agenda-row__time">{{ time() }}</span>
    <span class="gbt-agenda-row__words">
      <span class="gbt-agenda-row__title">{{ title() }}</span>
      @if (place()) {
        <span class="gbt-agenda-row__place">{{ place() }}</span>
      }
    </span>
  `,
  styleUrl: './agenda-row.scss',
  host: { '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AgendaRow {
  title = input.required<string>()
  time = input.required<string>()
  place = input('')
  color = input<string | null>(null)
}
