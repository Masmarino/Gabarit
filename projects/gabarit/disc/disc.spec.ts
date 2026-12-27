import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Disc } from './disc'

@Component({
  imports: [Disc],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <gbt-disc color="var(--bg-track)" icon="lock" />
    <gbt-disc color="#c2502d" to="#4c5bd4" size="48" icon="sparkles" iconSize="22" ink="#fff" />
    <gbt-disc color="var(--color-success-vivid-base)" size="12" glow="8" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Disc)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Disc', () => {
  it('takes one colour, or two', () => {
    const { fixture, host } = setup({ color: 'rgb(255, 0, 0)' })
    expect(host.style.background).toBe('rgb(255, 0, 0)')
    fixture.componentRef.setInput('to', 'rgb(0, 0, 255)')
    fixture.detectChanges()
    expect(host.style.background).toContain('linear-gradient')
  })

  it('draws an icon only when asked', () => {
    const { fixture, host } = setup()
    expect(host.querySelector('gbt-icon')).toBeNull()
    fixture.componentRef.setInput('icon', 'lock')
    fixture.detectChanges()
    expect(host.querySelector('gbt-icon')).not.toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
