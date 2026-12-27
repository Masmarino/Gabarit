import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { VoiceOverlayRow } from './voice-overlay'

@Component({
  imports: [VoiceOverlayRow, Avatar],
  template: `<div style="padding:1rem;background:#5a6b7a;width:200px">
    <gbt-voice-overlay-row name="Ada" [speaking]="true"
      ><gbt-avatar name="Ada" size="sm"
    /></gbt-voice-overlay-row>
    <gbt-voice-overlay-row name="Sam" [muted]="true"
      ><gbt-avatar name="Sam" size="sm"
    /></gbt-voice-overlay-row>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(VoiceOverlayRow)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('VoiceOverlayRow', () => {
  it('says who is muted', () => {
    const { host } = setup({ name: 'Sam', muted: true })
    expect(host.querySelector('gbt-icon')).not.toBeNull()
    expect(host.textContent).toContain('muted')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
