import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { OverlayPill } from './overlay-pill'

@Component({
  imports: [OverlayPill],
  template: `<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#5a6b7a">
    <gbt-overlay-pill label="Marie" icon="mic-off" iconColor="#ff9c8a" />
    <gbt-overlay-pill label="Sam" size="compact" />
    <gbt-overlay-pill label="Shared screen" icon="monitor" size="bar" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(OverlayPill)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('OverlayPill', () => {
  it('writes the name after its icon', () => {
    const { host } = setup({ label: 'Marie', icon: 'mic-off', size: 'bar' })
    expect(host.querySelector('gbt-icon')).not.toBeNull()
    expect(host.textContent!.trim()).toBe('Marie')
    expect(host.dataset['size']).toBe('bar')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
