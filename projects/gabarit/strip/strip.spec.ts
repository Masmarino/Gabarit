import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Strip } from './strip'

@Component({
  imports: [Strip],
  template: `<div style="width:320px">
    <gbt-strip style="padding:10px 14px">To: Marie, Hugo</gbt-strip>
    <gbt-strip line="above" style="padding:10px 14px;margin-top:40px">2 files, 3 MB</gbt-strip>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Strip)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Strip', () => {
  it('puts its hairline under it, or over it', () => {
    const { fixture, host } = setup()
    expect(host.dataset['line']).toBe('below')
    fixture.componentRef.setInput('line', 'above')
    fixture.detectChanges()
    expect(host.dataset['line']).toBe('above')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
