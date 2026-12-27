import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { SpeakingRing, PulseRings } from './pulse'

@Component({
  imports: [SpeakingRing, PulseRings],
  template: `<div style="display:flex;gap:4rem;padding:2rem">
    <span
      style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"
      ><gbt-speaking-ring
    /></span>
    <span
      style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"
      ><gbt-pulse-rings
    /></span>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(SpeakingRing)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('SpeakingRing', () => {
  it('has a ring that stays and a wave', () => {
    const { host } = setup()
    expect(host.querySelectorAll('i').length).toBe(2)
    expect(host.getAttribute('aria-hidden')).toBe('true')
  })

  it('rings with as many waves as asked', () => {
    const fixture = TestBed.createComponent(PulseRings)
    fixture.componentRef.setInput('count', 3)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelectorAll('i').length).toBe(3)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
