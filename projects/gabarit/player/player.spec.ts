import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { MiniPlayer, NowPlaying, PlayingTitle, Scrubber, PlayerToggle, PlayerNote } from './player'

@Component({
  imports: [
    MiniPlayer,
    NowPlaying,
    PlayingTitle,
    Scrubber,
    PlayerToggle,
    PlayerNote,
    Artwork,
    MediaButton,
  ],
  template: `<div style="display:grid;gap:16px;width:360px">
    <gbt-now-playing label="Now playing" tint="#7a4e9c">
      <gbt-playing-title title="Harbour" subtitle="Lea Martin"
        ><gbt-artwork [size]="180" tint="#7a4e9c"
      /></gbt-playing-title>
      <gbt-scrubber
        foot
        label="Position"
        [share]="0.4"
        elapsed="1:12"
        left="-2:03"
        mark="Lossless"
      />
      <div foot style="display:flex;justify-content:center;gap:8px">
        <button
          gbtPlayerToggle
          type="button"
          icon="shuffle"
          [on]="true"
          aria-label="Shuffle"
        ></button>
        <button
          gbtPlayerToggle
          type="button"
          icon="repeat"
          [on]="false"
          aria-label="Repeat"
        ></button>
        <button
          gbtPlayerToggle
          type="button"
          icon="clock"
          note="12 min"
          aria-label="Timer, 12 min"
        ></button>
      </div>
      <gbt-player-note foot icon="monitor">Living room</gbt-player-note>
    </gbt-now-playing>
    <gbt-mini-player
      title="Harbour"
      subtitle="Lea Martin"
      label="Harbour, Lea Martin: open the player"
      ><gbt-artwork cover [size]="34" [radius]="6" tint="#7a4e9c" /><button
        gbtMediaButton
        type="button"
        icon="pause"
        aria-label="Pause"
      ></button
      ><button gbtMediaButton type="button" icon="skip-forward" aria-label="Next"></button
    ></gbt-mini-player>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MiniPlayer)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MiniPlayer', () => {
  it('opens from its titles, not from its buttons', () => {
    const { fixture, host } = setup({ title: 'Harbour', label: 'Harbour: open the player' })
    const opened = vi.fn()
    fixture.componentInstance.opened.subscribe(opened)
    host.querySelector('button')!.click()
    expect(opened).toHaveBeenCalledOnce()
  })

  it('moves in the track by keyboard as by hand', () => {
    const fixture = TestBed.createComponent(Scrubber)
    fixture.componentRef.setInput('label', 'Position')
    fixture.componentRef.setInput('elapsed', '1:12')
    fixture.detectChanges()
    const seek = vi.fn()
    fixture.componentInstance.seek.subscribe(seek)
    const range: HTMLInputElement = fixture.nativeElement.querySelector('input')
    range.value = '0.5'
    range.dispatchEvent(new Event('input'))
    expect(seek).toHaveBeenCalledWith(0.5)
    expect(range.getAttribute('aria-valuetext')).toBe('1:12')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
