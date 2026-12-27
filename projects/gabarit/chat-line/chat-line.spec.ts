import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ChatLine } from './chat-line'

@Component({
  imports: [ChatLine],
  template: `<div style="display:grid;gap:8px;width:380px">
    <gbt-chat-line side="asked">What do I have tomorrow?</gbt-chat-line>
    <gbt-chat-line>Two appointments: the dentist at 9, the train at 17:12.</gbt-chat-line>
    <gbt-chat-line side="notice">Added to your notes</gbt-chat-line>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ChatLine)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ChatLine', () => {
  it('keeps the place of the assistant beside its answers only', () => {
    const { fixture, host } = setup()
    expect(host.querySelector('.gbt-chat-line__avatar')).not.toBeNull()
    fixture.componentRef.setInput('side', 'asked')
    fixture.detectChanges()
    expect(host.querySelector('.gbt-chat-line__avatar')).toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
