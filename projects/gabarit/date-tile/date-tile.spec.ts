import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { DateTile } from './date-tile'

@Component({
  imports: [DateTile],
  template: `<div style="display:flex;gap:1rem">
    <gbt-date-tile day="FRI." number="14" />
    <gbt-date-tile day="SAT." number="15" tint="var(--color-success-text)" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(DateTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('DateTile', () => {
  it('writes the day over its number', () => {
    const { host } = setup({ day: 'FRI.', number: 14 })
    expect(host.querySelector('.gbt-date-tile__day')!.textContent).toBe('FRI.')
    expect(host.querySelector('.gbt-date-tile__number')!.textContent).toBe('14')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
