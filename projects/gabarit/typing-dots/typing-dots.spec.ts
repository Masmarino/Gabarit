import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { TypingDots } from './typing-dots'

@Component({
  imports: [TypingDots],
  template: `<div style="display:flex;gap:2rem">
    <gbt-typing-dots label="Marie is typing" />
    <gbt-typing-dots label="Sam is typing" [bubble]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(TypingDots)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('TypingDots', () => {
  it('is a status with a name', () => {
    const { host } = setup({ label: 'Marie is typing' })
    expect(host.getAttribute('role')).toBe('status')
    expect(host.getAttribute('aria-label')).toBe('Marie is typing')
    expect(host.querySelectorAll('i').length).toBe(3)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
