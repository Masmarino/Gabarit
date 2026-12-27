import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { DayDisc } from './day-disc'

@Component({
  imports: [DayDisc],
  template: `<div style="display:flex;gap:.25rem">
    <gbt-day-disc label="Sunday 30 November" [number]="30" [outside]="true" />
    <gbt-day-disc label="Monday 1 December" [number]="1" />
    <gbt-day-disc label="Tuesday 2 December" [number]="2" [today]="true" />
    <gbt-day-disc label="Wednesday 3 December" [number]="3" [chosen]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(DayDisc)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('DayDisc', () => {
  it('says the whole date, today and the choice', () => {
    const { host } = setup({ label: 'Tuesday 2 December', number: 2, today: true, chosen: true })
    const day = host.querySelector('button')!
    expect(day.getAttribute('aria-label')).toBe('Tuesday 2 December')
    expect(day.getAttribute('aria-current')).toBe('date')
    expect(day.getAttribute('aria-pressed')).toBe('true')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
