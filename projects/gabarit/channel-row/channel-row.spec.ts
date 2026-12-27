import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MentionCount } from '@masmarino/gabarit/mention-count'
import { ChannelRow, VoicePresenceRow } from './channel-row'

@Component({
  imports: [ChannelRow, VoicePresenceRow, Avatar, MentionCount],
  template: `<div style="width:240px">
    <button gbtChannelRow type="button" title="general" [selected]="true"></button>
    <button gbtChannelRow type="button" title="photos" [news]="true">
      <gbt-mention-count [count]="3" />
    </button>
    <button gbtChannelRow type="button" title="archives" [faded]="true"></button>
    <button gbtChannelRow type="button" title="Lounge" icon="volume"></button>
    <gbt-voice-presence-row name="Marie" [speaking]="true" [live]="true"
      ><gbt-avatar name="Marie Curie" size="sm"
    /></gbt-voice-presence-row>
    <gbt-voice-presence-row name="Sam" [muted]="true"
      ><gbt-avatar name="Sam" size="sm"
    /></gbt-voice-presence-row>
  </div>`,
})
class Examples {}

describe('ChannelRow', () => {
  it('marks the open one and the one with something new', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const rows: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button[gbtChannelRow]')]
    expect(rows[0].getAttribute('aria-current')).toBe('true')
    expect(rows[1].classList).toContain('gbt-channel-row--news')
    expect(rows[2].classList).toContain('gbt-channel-row--faded')
  })

  it('says who is muted', () => {
    const fixture = TestBed.createComponent(VoicePresenceRow)
    fixture.componentRef.setInput('name', 'Sam')
    fixture.componentRef.setInput('muted', true)
    fixture.detectChanges()
    expect(fixture.nativeElement.textContent).toContain('muted')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
