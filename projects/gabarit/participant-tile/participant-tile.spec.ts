import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { ParticipantTile } from './participant-tile'

@Component({
  imports: [ParticipantTile, Avatar],
  template: `<div
    style="display:grid;grid-template-columns:repeat(2,190px);gap:10px;padding:10px;background:#0e0d0c"
  >
    <gbt-participant-tile name="Marie" speaking
      ><gbt-avatar name="Marie Curie" size="lg"
    /></gbt-participant-tile>
    <gbt-participant-tile name="Hugo" [states]="['mic-off']" said="microphone off"
      ><gbt-avatar name="Hugo Petit" size="lg"
    /></gbt-participant-tile>
    <gbt-participant-tile name="Camille with a long name" sharing
      ><gbt-avatar name="Camille Roy" size="lg"
    /></gbt-participant-tile>
    <gbt-participant-tile name="Noa" compact style="width:96px"
      ><gbt-avatar name="Noa" size="sm"
    /></gbt-participant-tile>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ParticipantTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ParticipantTile', () => {
  it('says who it is, and what is cut', () => {
    const { host } = setup({
      name: 'Hugo',
      states: ['mic-off'],
      said: 'microphone off',
      speaking: true,
    })
    expect(host.getAttribute('aria-label')).toBe('Hugo')
    expect(host.textContent).toContain('microphone off')
    expect(host.classList).toContain('gbt-participant-tile--speaking')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
