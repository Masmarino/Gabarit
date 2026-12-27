import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Dot } from './dot'

@Component({
  imports: [Dot],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <gbt-dot />
    <gbt-dot color="var(--color-success-vivid-base)" glow="6" />
    <gbt-dot color="var(--color-error-vivid-base)" size="12" rim="2" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Dot)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Dot', () => {
  it('is 8 pixels of the accent, ignored by screen readers', () => {
    const { host } = setup()
    expect(host.style.getPropertyValue('--size')).toBe('8px')
    expect(host.style.getPropertyValue('--color')).toBe('var(--accent)')
    expect(host.getAttribute('aria-hidden')).toBe('true')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
