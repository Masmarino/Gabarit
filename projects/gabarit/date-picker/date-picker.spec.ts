import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import {
  setup,
  trigger,
  panel,
  monthLabel,
  dayCell,
  clearButton,
  open,
  NgModelHostComponent,
} from './testing/date-picker-testing'
describe('DatePicker — ngModel integration', () => {
  it('updates the bound model when a day is selected', () => {
    const fixture = TestBed.createComponent(NgModelHostComponent)
    fixture.detectChanges()

    fixture.nativeElement.querySelector('.gbt-date-picker__trigger').click()
    fixture.detectChanges()

    const cell = [...fixture.nativeElement.querySelectorAll('.gbt-date-picker__day')].find(
      (el: HTMLElement) => el.textContent?.trim() === '15',
    ) as HTMLElement
    cell.click()
    fixture.detectChanges()

    expect(fixture.componentInstance.date?.getDate()).toBe(15)
  })
})

describe('DatePicker', () => {
  it('shows the placeholder when no date is selected', () => {
    const fixture = setup()
    fixture.componentRef.setInput('placeholder', 'Pick a date')
    fixture.detectChanges()
    expect(trigger(fixture).textContent).toContain('Pick a date')
  })

  it('shows the formatted date once written (writeValue)', () => {
    const fixture = setup()
    fixture.componentInstance.writeValue(new Date(2024, 2, 15))
    fixture.detectChanges()
    expect(trigger(fixture).textContent).toContain('Mar 15, 2024')
  })

  it('renders no panel by default, and a grid of day cells once opened', () => {
    const fixture = setup()
    expect(panel(fixture)).toBeNull()

    open(fixture)

    expect(panel(fixture)).not.toBeNull()
    expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__day').length).toBeGreaterThan(
      0,
    )
  })

  it('renders a full 6-week grid (42 cells) for a month that genuinely needs one', () => {
    const fixture = setup()
    // December 2024 starts on a Sunday: it needs a sixth week.
    fixture.componentInstance.writeValue(new Date(2024, 11, 10))
    fixture.detectChanges()
    open(fixture)

    expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__day').length).toBe(42)
  })

  it("doesn't render a wholly-blank trailing week for a month that fits in fewer", () => {
    const fixture = setup()
    // June 2024 fits in five weeks.
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()
    open(fixture)

    expect(fixture.nativeElement.querySelectorAll('.gbt-date-picker__day').length).toBe(35)
  })

  it("doesn't show a day number for leading/trailing days outside the current month", () => {
    const fixture = setup()
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()
    open(fixture)

    const cells = [...fixture.nativeElement.querySelectorAll('.gbt-date-picker__day')]
    const outside = cells.filter((el: HTMLElement) => !el.hasAttribute('data-date'))
    expect(outside.length).toBeGreaterThan(0)
    expect(outside.every((el: HTMLElement) => el.textContent?.trim() === '')).toBe(true)
    expect(outside.every((el: HTMLElement) => el.tagName !== 'BUTTON')).toBe(true)
    expect(outside.every((el: HTMLElement) => el.getAttribute('role') === 'gridcell')).toBe(true)
  })

  it('opens showing the month of the selected date', () => {
    const fixture = setup()
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()

    open(fixture)

    expect(monthLabel(fixture)).toBe('June 2024')
  })

  it('opens showing the current month when no date is selected', () => {
    const fixture = setup()
    open(fixture)
    const now = new Date()
    const expected = new Intl.DateTimeFormat('en-US', { month: 'long', year: 'numeric' }).format(
      now,
    )
    expect(monthLabel(fixture)).toBe(expected)
  })

  it('selects a day on click, emits it, and closes the panel', () => {
    const fixture = setup()
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()
    let emitted: Date | null = null
    fixture.componentInstance.registerOnChange((v: Date | null) => (emitted = v))
    open(fixture)

    dayCell(fixture, new Date(2024, 5, 20))!.click()
    fixture.detectChanges()

    expect(emitted).toEqual(new Date(2024, 5, 20))
    expect(panel(fixture)).toBeNull()
    expect(trigger(fixture).textContent).toContain('Jun 20, 2024')
  })

  it("doesn't render a clickable cell for a day outside the current month", () => {
    const fixture = setup()
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()
    open(fixture)

    expect(dayCell(fixture, new Date(2024, 4, 27))).toBeNull()
  })

  it('closes the panel and returns focus to the trigger on Escape', () => {
    const fixture = setup()
    open(fixture)

    fixture.nativeElement.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
    )
    fixture.detectChanges()

    expect(panel(fixture)).toBeNull()
    expect(document.activeElement).toBe(trigger(fixture))
  })

  it('closes the panel on an outside click', () => {
    const fixture = setup()
    open(fixture)

    document.body.dispatchEvent(new MouseEvent('click', { bubbles: true }))
    fixture.detectChanges()

    expect(panel(fixture)).toBeNull()
  })

  it('puts the month heading(s) on the same row as the previous/next buttons', () => {
    const fixture = setup()
    fixture.componentRef.setInput('visibleMonths', 2)
    fixture.componentInstance.writeValue(new Date(2024, 5, 10))
    fixture.detectChanges()
    open(fixture)

    const nav = fixture.nativeElement.querySelector('.gbt-date-picker__nav')
    expect(nav.querySelectorAll('.gbt-date-picker__month-heading').length).toBe(2)
    expect(
      fixture.nativeElement.querySelector(
        '.gbt-date-picker__month .gbt-date-picker__month-heading',
      ),
    ).toBeNull()
  })

  it('disables the trigger when disabled', () => {
    const fixture = setup()
    fixture.componentRef.setInput('disabled', true)
    fixture.detectChanges()
    expect(trigger(fixture).disabled).toBe(true)
  })

  it('does not open when disabled', () => {
    const fixture = setup()
    fixture.componentRef.setInput('disabled', true)
    fixture.detectChanges()
    trigger(fixture).click()
    fixture.detectChanges()
    expect(panel(fixture)).toBeNull()
  })

  it('disables via setDisabledState (form-driven)', () => {
    const fixture = setup()
    fixture.componentInstance.setDisabledState(true)
    fixture.detectChanges()
    expect(trigger(fixture).disabled).toBe(true)
  })

  describe('clearable', () => {
    it('renders no clear button by default, even with a value', () => {
      const fixture = setup()
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      expect(clearButton(fixture)).toBeNull()
    })

    it('renders no clear button when clearable but no value is selected', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.detectChanges()
      expect(clearButton(fixture)).toBeNull()
    })

    it('renders a clear button once clearable and a value is selected', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      expect(clearButton(fixture)).not.toBeNull()
    })

    it('clears the value, emits null, and hides itself when clicked', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      let emitted: Date | null | undefined
      fixture.componentInstance.registerOnChange((v: Date | null) => (emitted = v))

      clearButton(fixture)!.click()
      fixture.detectChanges()

      expect(emitted).toBeNull()
      expect(trigger(fixture).textContent).toContain('Select a date…')
      expect(clearButton(fixture)).toBeNull()
    })

    it('does not open the panel when the clear button is clicked', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()

      clearButton(fixture)!.click()
      fixture.detectChanges()

      expect(panel(fixture)).toBeNull()
    })

    it('hides the clear button when disabled, even with a value', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentRef.setInput('disabled', true)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      expect(clearButton(fixture)).toBeNull()
    })

    it('uses the provided clear label', () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentRef.setInput('clearLabel', 'Effacer')
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      expect(clearButton(fixture)!.getAttribute('aria-label')).toBe('Effacer')
    })

    it('has no a11y violations with the clear button visible', async () => {
      const fixture = setup()
      fixture.componentRef.setInput('clearable', true)
      fixture.componentInstance.writeValue(new Date(2024, 5, 10))
      fixture.detectChanges()
      await expectNoA11yViolations(fixture.nativeElement)
    })
  })

  it('uses Monday-start weekdays by default', () => {
    const fixture = setup()
    open(fixture)
    const labels = [...fixture.nativeElement.querySelectorAll('.gbt-date-picker__weekday')].map(
      (el: HTMLElement) => el.textContent?.trim(),
    )
    expect(labels[0]).toBe('Mon')
    expect(labels[6]).toBe('Sun')
  })

  it('supports Sunday-start weeks via weekStartsOn', () => {
    const fixture = setup()
    fixture.componentRef.setInput('weekStartsOn', 0)
    fixture.detectChanges()
    open(fixture)
    const labels = [...fixture.nativeElement.querySelectorAll('.gbt-date-picker__weekday')].map(
      (el: HTMLElement) => el.textContent?.trim(),
    )
    expect(labels[0]).toBe('Sun')
    expect(labels[6]).toBe('Sat')
  })

  it('has no a11y violations, closed', async () => {
    await expectNoA11yViolations(setup().nativeElement)
  })

  it('has no a11y violations, open', async () => {
    const fixture = setup()
    open(fixture)
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
