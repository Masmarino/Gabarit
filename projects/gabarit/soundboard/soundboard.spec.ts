import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Soundboard, SoundTile, SoundSection, Offer } from './soundboard'

@Component({
  imports: [Soundboard, SoundTile, SoundSection, Offer],
  template: `<gbt-soundboard label="Sounds">
      <gbt-sound-section>Friends</gbt-sound-section>
      <button gbtSoundTile type="button" name="Applause">👏</button>
      <button gbtSoundTile type="button" name="Drum roll">🥁</button>
      <button gbtSoundTile type="button" name="A very long name of sound">🎺</button>
      <gbt-sound-section>Family</gbt-sound-section>
      <button gbtSoundTile type="button" name="Bell">🔔</button>
    </gbt-soundboard>
    <button gbtOffer type="button" style="width:288px;margin-top:8px">
      Use sounds from elsewhere
    </button>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Soundboard)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Soundboard', () => {
  it('says that there is no sound', () => {
    const { host } = setup({ label: 'Sounds', empty: 'No sound yet.' })
    expect(host.getAttribute('aria-label')).toBe('Sounds')
    expect(host.textContent).toContain('No sound yet.')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
