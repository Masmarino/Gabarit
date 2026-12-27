import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Ring } from './ring'

@Component({
  imports: [Ring],
  template: `<gbt-ring color="var(--accent)" gap="4">
    <span style="width:40px;height:40px;border-radius:50%;background:var(--bg-track)"></span>
  </gbt-ring>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Ring)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Ring', () => {
  it('surrounds what it holds, at a distance', () => {
    const { host } = setup({ color: 'red', gap: 4 })
    expect(host.style.borderColor).toBe('red')
    expect(host.style.padding).toBe('4px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
