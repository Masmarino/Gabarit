import { Component } from '@angular/core'
import { FormsModule } from '@angular/forms'
import { TestBed } from '@angular/core/testing'
import { DatePicker } from '../date-picker'

export function setup() {
  const fixture = TestBed.createComponent(DatePicker)
  fixture.componentRef.setInput('locale', 'en-US')
  fixture.detectChanges()
  return fixture
}

export const trigger = (f: ReturnType<typeof setup>): HTMLButtonElement =>
  f.nativeElement.querySelector('.gbt-date-picker__trigger')

export const panel = (f: ReturnType<typeof setup>): HTMLElement | null =>
  f.nativeElement.querySelector('.gbt-date-picker__panel')

export const selects = (f: ReturnType<typeof setup>): HTMLSelectElement[] => [
  ...f.nativeElement.querySelectorAll('.gbt-date-picker__select'),
]

export const monthLabel = (f: ReturnType<typeof setup>): string => {
  const [monthSelect, yearSelect] = selects(f)
  const monthText = monthSelect.options[monthSelect.selectedIndex].text
  return `${monthText} ${yearSelect.value}`
}

export const secondMonthLabel = (f: ReturnType<typeof setup>): string | null =>
  f.nativeElement.querySelector('.gbt-date-picker__month-label')?.textContent?.trim() ?? null

export const dayCell = (f: ReturnType<typeof setup>, date: Date): HTMLButtonElement | null => {
  const iso = `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, '0')}-${String(
    date.getDate(),
  ).padStart(2, '0')}`
  return f.nativeElement.querySelector(`[data-date="${iso}"]`)
}

export const clearButton = (f: ReturnType<typeof setup>): HTMLButtonElement | null =>
  f.nativeElement.querySelector('.gbt-date-picker__clear')

export const focusedCell = (f: ReturnType<typeof setup>): HTMLButtonElement | null =>
  f.nativeElement.querySelector('.gbt-date-picker__day[tabindex="0"]')

export function open(f: ReturnType<typeof setup>): void {
  trigger(f).click()
  f.detectChanges()
}

@Component({
  imports: [DatePicker, FormsModule],
  template: `<gbt-date-picker [(ngModel)]="date" />`,
})
export class NgModelHostComponent {
  date: Date | null = null
}
