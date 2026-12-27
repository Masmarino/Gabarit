import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { DragPreview } from './drag-preview'

@Component({
  imports: [DragPreview],
  template: `<div style="display:flex;gap:12px">
    <gbt-drag-preview icon="mail">3 mails</gbt-drag-preview
    ><gbt-drag-preview icon="folder" tint="#7a4e9c">Friends</gbt-drag-preview>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(DragPreview)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('DragPreview', () => {
  it('is not read: what is dragged is said elsewhere', () => {
    const { host } = setup({ icon: 'mail' })
    expect(host.getAttribute('aria-hidden')).toBe('true')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
