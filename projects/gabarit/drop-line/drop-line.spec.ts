import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { DropLine } from './drop-line'

@Component({
  imports: [DropLine],
  template: `<div style="position:relative;padding:.75rem;width:240px">
    General<gbt-drop-line at="below" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(DropLine)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('DropLine', () => {
  it('lies above the row, or below', () => {
    const { fixture, host } = setup()
    expect(host.classList).not.toContain('gbt-drop-line--below')
    fixture.componentRef.setInput('at', 'below')
    fixture.detectChanges()
    expect(host.classList).toContain('gbt-drop-line--below')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
