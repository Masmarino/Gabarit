import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import {
  setup,
  panel,
  selects,
  monthLabel,
  secondMonthLabel,
  dayCell,
  focusedCell,
  open,
} from './testing/date-picker-testing'

describe('DatePicker', () => {
  describe('visibleMonths', () => {
    it('shows a single month by default', () => {
      const fixture = setup()
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)

      expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__month').length).toBe(1)
      expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__day').length).toBe(35)
    })

    it('shows two consecutive months when visibleMonths is 2', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)

      expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__month').length).toBe(2)
      expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__day').length).toBe(70)
      expect(monthLabel(fixture)).toBe('June 2024')
      expect(secondMonthLabel(fixture)).toBe('July 2024')
    })

    it('keeps both visible months the same height, even if only one needs the extra week', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 10, 10))
      fixture.detectChanges()
      open(fixture)

      const grids = [...fixture.nativeElement.querySelectorAll('.gbt-date-picker__grid')]
      const rowCounts = grids.map(
        (g: HTMLElement) =>
          g.querySelectorAll('.gbt-date-picker__row:not(.gbt-date-picker__row--head)').length,
      )
      expect(rowCounts).toEqual([6, 6])
    })

    it('shifts both visible months together via the next/previous buttons', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)

      fixture.nativeElement
        .querySelector('.gbt-date-picker__nav-button[aria-label="Next month"]')
        .click()
      fixture.detectChanges()

      expect(monthLabel(fixture)).toBe('July 2024')
      expect(secondMonthLabel(fixture)).toBe('August 2024')
    })

    it('moves focus into the second visible month without shifting the view', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 5, 30))
      fixture.detectChanges()
      open(fixture)

      focusedCell(fixture)!.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }),
      )
      fixture.detectChanges()

      expect(monthLabel(fixture)).toBe('June 2024')
      expect(secondMonthLabel(fixture)).toBe('July 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 6, 1)))
    })

    it('slides the view forward by one month when focus moves past the last visible month', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 6, 31))
      fixture.detectChanges()
      open(fixture)

      focusedCell(fixture)!.dispatchEvent(
        new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }),
      )
      fixture.detectChanges()

      expect(monthLabel(fixture)).toBe('July 2024')
      expect(secondMonthLabel(fixture)).toBe('August 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 7, 1)))
    })

    it('selects a day clicked in the second visible month', () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      let emitted: Date | null = null
      fixture.componentInstance.registerOnChange((v: Date | null) => (emitted = v))
      open(fixture)

      dayCell(fixture, new Date(2024, 6, 15))!.click()
      fixture.detectChanges()

      expect(emitted).toEqual(new Date(2024, 6, 15))
      expect(panel(fixture)).toBeNull()
    })

    it('has no a11y violations with two visible months', async () => {
      const fixture = setup()
      fixture.componentRef.setInput('visibleMonths', 2)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)
      await expectNoA11yViolations(fixture.nativeElement)
    })
  })

  describe('month/year select navigation', () => {
    it('jumps to the chosen month without changing the year', () => {
      const fixture = setup()
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)

      const [monthSelect] = selects(fixture)
      monthSelect.value = '0'
      monthSelect.dispatchEvent(new Event('change'))
      fixture.detectChanges()

      expect(monthLabel(fixture)).toBe('January 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 0, 10)))
    })

    it('jumps to the chosen year without changing the month', () => {
      const fixture = setup()
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      open(fixture)

      const [, yearSelect] = selects(fixture)
      yearSelect.value = '2030'
      yearSelect.dispatchEvent(new Event('change'))
      fixture.detectChanges()

      expect(monthLabel(fixture)).toBe('June 2030')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2030, 5, 10)))
    })

    it('clamps the focused day when jumping to a shorter month', () => {
      const fixture = setup()
      fixture.componentInstance.writeValue(new Date(2024, 0, 31))
      fixture.detectChanges()
      open(fixture)

      const [monthSelect] = selects(fixture)
      monthSelect.value = '1'
      monthSelect.dispatchEvent(new Event('change'))
      fixture.detectChanges()

      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 1, 29)))
    })

    it('bounds the year options to minYear/maxYear', () => {
      const fixture = setup()
      fixture.componentRef.setInput('minYear', 2020)
      fixture.componentRef.setInput('maxYear', 2022)
      fixture.componentInstance.writeValue(new Date(2021, 5, 10))
      fixture.detectChanges()
      open(fixture)

      const [, yearSelect] = selects(fixture)
      const years = [...yearSelect.options].map((o) => o.value)
      expect(years).toEqual(['2020', '2021', '2022'])
    })
  })
})
