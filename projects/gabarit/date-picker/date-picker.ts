import { ChangeDetectionStrategy, Component, computed, forwardRef, input } from '@angular/core'
import { NG_VALUE_ACCESSOR } from '@angular/forms'
import { Icon } from '@masmarino/gabarit/icon'
import { CalendarField, type VisibleMonths } from './calendar-field'
import { isSameDay } from './date-picker-calendar'

let nextId = 0

@Component({
  selector: 'gbt-date-picker',
  imports: [Icon],
  templateUrl: './date-picker.html',
  styleUrls: ['./calendar-field.scss', './date-picker.scss'],
  changeDetection: ChangeDetectionStrategy.OnPush,
  providers: [
    { provide: NG_VALUE_ACCESSOR, useExisting: forwardRef(() => DatePicker), multi: true },
  ],
})
export class DatePicker extends CalendarField<Date> {
  readonly id = input<string>(`gbt-date-picker-${++nextId}`)
  placeholder = input<string>('Select a date…')
  clearLabel = input<string>('Clear date')
  readonly visibleMonths = input<VisibleMonths>(1)

  protected readonly triggerLabel = computed(() => {
    const value = this.value()
    return value ? this.dateFormatter().format(value) : ''
  })

  protected isSelected(date: Date): boolean {
    const value = this.value()
    return value !== null && isSameDay(value, date)
  }

  protected override firstDate(value: Date): Date {
    return value
  }

  protected override selectDay(date: Date): void {
    if (this.isDisabled()) {
      return
    }
    this.panel.focusedDate.set(date)
    this.panel.ensureVisible(date)
    this.commit(date)
    this.panel.close(true)
  }
}
