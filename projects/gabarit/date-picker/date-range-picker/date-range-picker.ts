import {
  ChangeDetectionStrategy,
  Component,
  computed,
  forwardRef,
  input,
  signal,
} from '@angular/core'
import { NG_VALUE_ACCESSOR } from '@angular/forms'
import { Icon } from '@masmarino/gabarit/icon'
import { CalendarField, type VisibleMonths } from '../calendar-field'
import { isSameDay } from '../date-picker-calendar'

export interface DateRangeValue {
  start: Date
  end: Date | null
}

let nextId = 0

@Component({
  selector: 'gbt-date-range-picker',
  imports: [Icon],
  templateUrl: './date-range-picker.html',
  styleUrls: ['../calendar-field.scss', './date-range-picker.scss'],
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [
    { provide: NG_VALUE_ACCESSOR, useExisting: forwardRef(() => DateRangePicker), multi: true },
  ],
})
export class DateRangePicker extends CalendarField<DateRangeValue> {
  readonly id = input<string>(`gbt-date-range-picker-${++nextId}`)
  placeholder = input<string>('Select a date range…')
  clearLabel = input<string>('Clear date range')
  readonly visibleMonths = input<VisibleMonths>(2)
  rangeStatus = input<(start: string | null, end: string | null) => string>((start, end) => {
    if (!start) return ''
    if (!end) return `${start} selected as the start date. Choose an end date.`
    return `Date range: ${start} to ${end}.`
  })

  private readonly draftStart = signal<Date | null>(null)
  private readonly draftEnd = signal<Date | null>(null)
  protected readonly hoveredDate = signal<Date | null>(null)

  protected readonly triggerLabel = computed(() => {
    const value = this.value()
    if (!value) return ''
    const formatter = this.dateFormatter()
    if (!value.end) return formatter.format(value.start)
    return `${formatter.format(value.start)} – ${formatter.format(value.end)}`
  })

  private readonly previewBounds = computed<{ lower: Date; upper: Date } | null>(() => {
    const start = this.draftStart()
    const other = this.draftEnd() ?? this.hoveredDate()
    if (!start || !other) return null
    return start.getTime() <= other.getTime()
      ? { lower: start, upper: other }
      : { lower: other, upper: start }
  })

  protected readonly isPreviewing = computed(
    () => this.draftStart() !== null && this.draftEnd() === null,
  )

  protected readonly statusMessage = computed(() => {
    const start = this.draftStart()
    if (!start) return ''
    const formatter = this.dateFormatter()
    const end = this.draftEnd()
    return this.rangeStatus()(formatter.format(start), end ? formatter.format(end) : null)
  })

  protected isRangeStartCap(date: Date): boolean {
    const bounds = this.previewBounds()
    return bounds !== null && isSameDay(date, bounds.lower)
  }

  protected isRangeEndCap(date: Date): boolean {
    const bounds = this.previewBounds()
    return bounds !== null && isSameDay(date, bounds.upper)
  }

  protected isInRange(date: Date): boolean {
    const bounds = this.previewBounds()
    return (
      bounds !== null &&
      date.getTime() > bounds.lower.getTime() &&
      date.getTime() < bounds.upper.getTime()
    )
  }

  protected override firstDate(value: DateRangeValue): Date {
    return value.start
  }

  protected override toggleOpen(): void {
    if (!this.panel.open()) {
      this.draftStart.set(this.value()?.start ?? null)
      this.draftEnd.set(this.value()?.end ?? null)
      this.hoveredDate.set(null)
    }
    super.toggleOpen()
  }

  protected override clear(event: Event): void {
    super.clear(event)
    if (!this.isDisabled()) {
      this.draftStart.set(null)
      this.draftEnd.set(null)
    }
  }

  protected override selectDay(date: Date): void {
    if (this.isDisabled()) {
      return
    }
    this.panel.focusedDate.set(date)
    this.panel.ensureVisible(date)

    const start = this.draftStart()
    if (!start || this.draftEnd()) {
      this.draftStart.set(date)
      this.draftEnd.set(null)
      this.panel.focusCellAfterRender()
      return
    }
    const [first, last] = start.getTime() <= date.getTime() ? [start, date] : [date, start]
    this.draftStart.set(first)
    this.draftEnd.set(last)
    this.commit({ start: first, end: last })
    this.onTouched()
    this.panel.close(true)
  }
}
