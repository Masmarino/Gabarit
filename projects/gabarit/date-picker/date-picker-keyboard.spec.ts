import { setup, panel, monthLabel, dayCell, focusedCell, open } from './testing/date-picker-testing'

describe('DatePicker', () => {
  describe('grid keyboard navigation', () => {
    function openOn(fixture: ReturnType<typeof setup>, date: Date) {
      fixture.componentInstance.writeValue(date)
      fixture.detectChanges()
      open(fixture)
    }

    function pressOnFocused(fixture: ReturnType<typeof setup>, key: string, shiftKey = false) {
      focusedCell(fixture)!.dispatchEvent(
        new KeyboardEvent('keydown', { key, shiftKey, bubbles: true }),
      )
      fixture.detectChanges()
    }

    it('starts with the selected day focused', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 5, 10)))
    })

    it('ArrowRight moves focus one day forward, rolling into the next month', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 30))

      pressOnFocused(fixture, 'ArrowRight')

      expect(monthLabel(fixture)).toBe('July 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 6, 1)))
    })

    it('ArrowLeft moves focus one day back, rolling into the previous month', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 1))

      pressOnFocused(fixture, 'ArrowLeft')

      expect(monthLabel(fixture)).toBe('May 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 4, 31)))
    })

    it('ArrowDown moves focus one week forward', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'ArrowDown')

      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 5, 17)))
    })

    it('ArrowUp moves focus one week back', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'ArrowUp')

      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 5, 3)))
    })

    it('Home moves focus to the start of the current week', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 13))

      pressOnFocused(fixture, 'Home')

      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 5, 10)))
    })

    it('End moves focus to the end of the current week', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 13))

      pressOnFocused(fixture, 'End')

      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 5, 16)))
    })

    it('PageDown moves the view forward a month, keeping the same day of month', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'PageDown')

      expect(monthLabel(fixture)).toBe('July 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 6, 10)))
    })

    it('PageUp moves the view back a month', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'PageUp')

      expect(monthLabel(fixture)).toBe('May 2024')
      expect(focusedCell(fixture)).toBe(dayCell(fixture, new Date(2024, 4, 10)))
    })

    it('Shift+PageDown moves the view forward a year', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'PageDown', true)

      expect(monthLabel(fixture)).toBe('June 2025')
    })

    it('Shift+PageUp moves the view back a year', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))

      pressOnFocused(fixture, 'PageUp', true)

      expect(monthLabel(fixture)).toBe('June 2023')
    })

    it('Enter selects the focused day and closes the panel', () => {
      const fixture = setup()
      openOn(fixture, new Date(2024, 5, 10))
      let emitted: Date | null = null
      fixture.componentInstance.registerOnChange((v: Date | null) => (emitted = v))

      pressOnFocused(fixture, 'ArrowRight')
      pressOnFocused(fixture, 'Enter')

      expect(emitted).toEqual(new Date(2024, 5, 11))
      expect(panel(fixture)).toBeNull()
    })
  })
})
