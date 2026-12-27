import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { Icon } from '@masmarino/gabarit/icon'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ProgressBar } from '@masmarino/gabarit/progress-bar'
import { Idea } from '@masmarino/gabarit/suggestion'
import {
  AssistantHeader,
  AssistantComposer,
  AssistantOffer,
  AssistantWelcome,
  InstallCard,
} from './assistant'

@Component({
  imports: [
    AssistantHeader,
    AssistantComposer,
    AssistantOffer,
    AssistantWelcome,
    InstallCard,
    Button,
    Icon,
    MediaButton,
    ProgressBar,
    Idea,
  ],
  template: `<div style="display:grid;gap:14px;width:360px">
    <gbt-assistant-header name="Nova" status="Thinking…"
      ><gbt-icon portrait name="sparkles" /><button
        gbtMediaButton
        type="button"
        icon="x"
        aria-label="Close"
      ></button
    ></gbt-assistant-header>
    <gbt-assistant-offer title="What can I do for you?" detail="In this conversation">
      <button gbtIdea type="button" look="row">Sum up what I missed</button>
      <button gbtIdea type="button" look="row" icon="calendar">Find an evening for everyone</button>
    </gbt-assistant-offer>
    <gbt-install-card
      title="Nova is on her way"
      message="You can close this window."
      note="1.2 GB of 2 GB"
      ><gbt-progress-bar progress label="Download" [share]="0.6" /><gbt-button
        size="small"
        variant="secondary"
        text="Pause"
    /></gbt-install-card>
    <gbt-assistant-composer
      ><input type="text" placeholder="Ask Nova" aria-label="Ask Nova" /><button
        after
        gbtMediaButton
        type="button"
        icon="arrow-up"
        aria-label="Send"
      ></button
    ></gbt-assistant-composer>
    <gbt-assistant-welcome
      title="Meet Nova"
      message="She helps you on this device, and tells no one."
      note="You can turn her off at any time."
      ><gbt-button text="Turn on"
    /></gbt-assistant-welcome>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(AssistantHeader)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('AssistantHeader', () => {
  it('says what it is doing as it changes', () => {
    const { host } = setup({ name: 'Nova', status: 'Thinking…' })
    expect(host.querySelector('h2')!.textContent).toBe('Nova')
    expect(host.querySelector('[role=status]')!.textContent).toBe('Thinking…')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
