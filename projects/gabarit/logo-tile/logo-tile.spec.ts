import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { LogoTile } from './logo-tile'

@Component({
  imports: [LogoTile],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <gbt-logo-tile initials="A" color="#b0452a" />
    <gbt-logo-tile initials="RL" color="#2a6b4f" size="48" radius="14" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(LogoTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('LogoTile', () => {
  it('shows its initials, never under a picture', () => {
    const { fixture, host } = setup({ initials: 'A' })
    expect(host.textContent!.trim()).toBe('A')
    fixture.componentRef.setInput('picture', 'data:,')
    fixture.detectChanges()
    expect(host.textContent!.trim()).toBe('')
    expect(host.querySelector('img')!.getAttribute('alt')).toBe('')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
