import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ColorBar } from './color-bar'

@Component({
  imports: [ColorBar],
  template: `<div style="display:flex;gap:1rem;height:40px">
    <gbt-color-bar />
    <gbt-color-bar color="var(--color-success-vivid-base)" />
    <gbt-color-bar color="var(--color-error-vivid-base)" glow="8" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ColorBar)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ColorBar', () => {
  it('takes its colour and is ignored by screen readers', () => {
    const { host } = setup({ color: 'red' })
    expect(host.style.getPropertyValue('--color')).toBe('red')
    expect(host.getAttribute('aria-hidden')).toBe('true')
  })

  it('lies on the edge of a card when asked', () => {
    const { host } = setup({ edge: 14 })
    expect(host.classList).toContain('gbt-color-bar--edge')
    expect(host.style.getPropertyValue('--edge')).toBe('14px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
