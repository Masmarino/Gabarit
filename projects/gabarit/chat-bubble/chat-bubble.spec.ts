import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ChatBubble, BubbleItem, VoiceNote, LinkPreview } from './chat-bubble'

@Component({
  imports: [ChatBubble, BubbleItem, VoiceNote, LinkPreview],
  template: `<div style="display:flex;flex-direction:column;gap:3px;width:360px">
    <gbt-chat-bubble>There is a room left, will you join us?</gbt-chat-bubble>
    <gbt-chat-bubble [last]="true"><gbt-voice-note time="0:12" [progress]="0.4" /></gbt-chat-bubble>
    <gbt-chat-bubble side="mine" style="align-self:end">I arrive by train at 9:12</gbt-chat-bubble>
    <gbt-chat-bubble side="mine" color="#2a6b4f" [last]="true" style="align-self:end"
      ><gbt-bubble-item title="Tickets.pdf" detail="120 KB"
    /></gbt-chat-bubble>
    <gbt-chat-bubble side="named">@Marie, are you there?</gbt-chat-bubble>
    <gbt-chat-bubble
      ><gbt-link-preview title="The refuge" summary="Open all winter." site="refuge.example"
    /></gbt-chat-bubble>
    <gbt-chat-bubble [faded]="true" [last]="true">Message deleted</gbt-chat-bubble>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ChatBubble)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ChatBubble', () => {
  it('says whose it is, and tightens the last corner', () => {
    const { host } = setup({ side: 'mine', last: true })
    expect(host.dataset['side']).toBe('mine')
    expect(host.classList).toContain('gbt-chat-bubble--last')
  })

  it('names the voice note button after what it does', () => {
    const fixture = TestBed.createComponent(VoiceNote)
    const toggled = vi.fn()
    fixture.componentInstance.pressed.subscribe(toggled)
    fixture.detectChanges()
    const button: HTMLButtonElement = fixture.nativeElement.querySelector('button')
    expect(button.getAttribute('aria-label')).toBe('Play')
    button.click()
    expect(toggled).toHaveBeenCalledOnce()
    fixture.componentRef.setInput('playing', true)
    fixture.detectChanges()
    expect(button.getAttribute('aria-label')).toBe('Pause')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
