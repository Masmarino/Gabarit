import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { PresenceDot } from './presence-dot'

@Component({
  imports: [PresenceDot],
  template: `<div style="display:flex;gap:1rem">
    <gbt-presence-dot presence="online" label="Online" size="18" />
    <gbt-presence-dot presence="away" label="Away" size="18" />
    <gbt-presence-dot presence="busy" label="Busy" size="18" />
    <gbt-presence-dot presence="offline" label="Offline" size="18" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(PresenceDot)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('PresenceDot', () => {
  it('says what it means only when asked', () => {
    const { fixture, host } = setup({ presence: 'online' })
    expect(host.getAttribute('aria-hidden')).toBe('true')
    fixture.componentRef.setInput('label', 'Online')
    fixture.detectChanges()
    expect(host.getAttribute('role')).toBe('img')
    expect(host.getAttribute('aria-hidden')).toBeNull()
  })

  it('changes with the presence', () => {
    const { host } = setup({ presence: 'busy' })
    expect(host.querySelector('i')!.dataset['presence']).toBe('busy')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
