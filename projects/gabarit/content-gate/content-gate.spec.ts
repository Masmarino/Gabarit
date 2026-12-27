import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ContentGate, WelcomeCard } from './content-gate'

@Component({
  imports: [ContentGate, WelcomeCard, Button, MediaButton],
  template: `<div style="width:440px">
    <gbt-welcome-card title="Welcome among the marmots" message="Say hello in the general channel."
      ><button gbtMediaButton type="button" icon="x" aria-label="Close"></button
    ></gbt-welcome-card>
    <div style="position:relative;height:290px;margin-top:12px">
      <gbt-content-gate
        mark="18+"
        title="For adults"
        message="This channel may hold pictures that are not for everyone."
        ><gbt-button size="small" text="Go in"
      /></gbt-content-gate>
    </div>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ContentGate)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ContentGate', () => {
  it('says what it warns of', () => {
    const { host } = setup({ mark: '18+', title: 'For adults' })
    expect(host.getAttribute('role')).toBe('region')
    expect(host.querySelector('h2')!.textContent).toBe('For adults')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
