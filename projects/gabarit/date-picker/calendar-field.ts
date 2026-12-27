import {
  Directive,
  ElementRef,
  Injector,
  type InputSignal,
  booleanAttribute,
  computed,
  inject,
  input,
  signal,
} from '@angular/core'
import type { ControlValueAccessor } from '@angular/forms'
import { followPageScroll } from '@masmarino/gabarit/floating-panel'
import { CalendarPanel } from './calendar-panel'
import type { WeekStartsOn } from './date-picker-calendar'

export type VisibleMonths = 1 | 2

const CURRENT_YEAR = new Date().getFullYear()

/** What the two date pickers share: the field, its calendar panel and their link with a form. */
@Directive({
  host: {
    '(document:click)': 'handleClickOutside($event)',
    '(keydown)': 'onEscape($event)',
    '(window:resize)': 'updatePanelPosition()',
  },
})
export abstract class CalendarField<T> implements ControlValueAccessor {
  abstract readonly id: InputSignal<string>
  abstract readonly visibleMonths: InputSignal<VisibleMonths>

  label = input<string>('')
  locale = input<string>('en-US')
  weekStartsOn = input<WeekStartsOn>(1)
  disabled = input(false, { transform: booleanAttribute })
  required = input(false, { transform: booleanAttribute })
  errorMessage = input<string | null>(null)
  previousMonthLabel = input<string>('Previous month')
  nextMonthLabel = input<string>('Next month')
  clearable = input(false, { transform: booleanAttribute })
  monthSelectLabel = input<string>('Month')
  yearSelectLabel = input<string>('Year')
  minYear = input<number>(CURRENT_YEAR - 100)
  maxYear = input<number>(CURRENT_YEAR + 10)

  protected readonly panel = new CalendarPanel({
    elementRef: inject(ElementRef),
    injector: inject(Injector),
    triggerSelector: '.gbt-date-picker__trigger',
    locale: () => this.locale(),
    weekStartsOn: () => this.weekStartsOn(),
    visibleMonths: () => this.visibleMonths(),
    minYear: () => this.minYear(),
    maxYear: () => this.maxYear(),
    onTouched: () => this.onTouched(),
  })

  protected readonly value = signal<T | null>(null)
  protected onChange: (value: T | null) => void = () => {}
  protected onTouched: () => void = () => {}

  private readonly formDisabled = signal(false)
  protected readonly isDisabled = computed(() => this.disabled() || this.formDisabled())
  protected readonly showClear = computed(
    () => this.clearable() && this.value() !== null && !this.isDisabled(),
  )

  protected readonly dateFormatter = computed(
    () => new Intl.DateTimeFormat(this.locale(), { dateStyle: 'medium' }),
  )

  constructor() {
    followPageScroll(() => this.updatePanelPosition())
  }

  /** The day the calendar opens on. */
  protected abstract firstDate(value: T): Date

  protected abstract selectDay(date: Date): void

  writeValue(value: T | null): void {
    this.value.set(value)
    if (value) {
      this.panel.show(this.firstDate(value))
    }
  }

  registerOnChange(fn: (value: T | null) => void): void {
    this.onChange = fn
  }

  registerOnTouched(fn: () => void): void {
    this.onTouched = fn
  }

  setDisabledState(isDisabled: boolean): void {
    this.formDisabled.set(isDisabled)
  }

  protected toggleOpen(): void {
    if (this.isDisabled()) {
      return
    }
    const value = this.value()
    this.panel.toggle(() => (value ? this.firstDate(value) : new Date()))
  }

  protected clear(event: Event): void {
    event.stopPropagation()
    if (this.isDisabled()) {
      return
    }
    this.commit(null)
    this.onTouched()
    this.panel.close(false)
  }

  protected commit(value: T | null): void {
    this.value.set(value)
    this.onChange(value)
  }

  protected onGridKeydown(event: KeyboardEvent): void {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault()
      this.selectDay(this.panel.focusedDate())
      return
    }
    this.panel.handleNavigationKeydown(event)
  }

  protected onEscape(event: KeyboardEvent): void {
    this.panel.onEscape(event)
  }

  protected handleClickOutside(event: MouseEvent): void {
    this.panel.handleClickOutside(event)
  }

  protected updatePanelPosition(): void {
    this.panel.updatePanelPosition()
  }
}
