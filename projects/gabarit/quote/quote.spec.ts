import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { ChatBubble } from '@masmarino/gabarit/chat-bubble'
import { Quote } from './quote'

@Component({
  imports: [Quote, ChatBubble],
  template: `<div style="display:grid;gap:8px;width:300px">
    <gbt-chat-bubble
      ><button gbtQuote type="button" author="Camille">
        See you there at noon, in front of the station
      </button>
      I will be there.</gbt-chat-bubble
    >
    <gbt-chat-bubble side="mine"
      ><gbt-quote author="Camille">See you there</gbt-quote> So will I.</gbt-chat-bubble
    >
  </div>`,
})
class Examples {}

describe('Quote', () => {
  it('says who said it, and dresses a native button', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const button: HTMLElement = fixture.nativeElement.querySelector('button')
    expect(button.querySelector('.gbt-quote__author')!.textContent).toBe('Camille')
    expect(fixture.nativeElement.querySelectorAll('.gbt-quote__text').length).toBe(2)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
