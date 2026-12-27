import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Equalizer } from './equalizer'

@Component({
  imports: [Equalizer],
  template: `<div style="display:flex;gap:1rem">
    <gbt-equalizer />
    <gbt-equalizer color="var(--color-success-vivid-base)" [paused]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Equalizer)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Equalizer', () => {
  it('has three bars, that stop when paused', () => {
    const { host } = setup({ paused: true })
    expect(host.querySelectorAll('i').length).toBe(3)
    expect(host.classList).toContain('gbt-equalizer--paused')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
