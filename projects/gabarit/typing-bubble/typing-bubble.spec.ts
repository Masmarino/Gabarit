import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { TypingBubble } from './typing-bubble'

@Component({
  imports: [TypingBubble],
  template: `<gbt-typing-bubble label="Camille is typing" />`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(TypingBubble)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('TypingBubble', () => {
  it('says who is typing', () => {
    const { host } = setup({ label: 'Camille is typing' })
    expect(host.querySelector('[role=status]')!.getAttribute('aria-label')).toBe(
      'Camille is typing',
    )
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
