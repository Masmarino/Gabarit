import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { LibraryRow, MediaRow, TrackRow, QueueRow } from './media-row'

@Component({
  imports: [LibraryRow, MediaRow, TrackRow, QueueRow, Artwork],
  template: `<div style="display:grid;gap:4px;width:340px">
    <button gbtLibraryRow type="button" icon="music" title="Albums"></button>
    <button gbtMediaRow type="button" title="Night walk" subtitle="Lea Martin">
      <gbt-artwork [size]="48" tint="#7a4e9c" />
    </button>
    <button
      gbtTrackRow
      type="button"
      number="1"
      title="First light"
      subtitle="Lea Martin"
      duration="3:24"
    ></button>
    <button
      gbtTrackRow
      type="button"
      number="2"
      title="Harbour"
      subtitle="Lea Martin"
      duration="4:02"
      playing
    ></button>
    <button
      gbtTrackRow
      type="button"
      rank="1"
      title="Blue hour"
      subtitle="Paul Noir"
      duration="2:51"
    >
      <gbt-artwork [size]="40" [radius]="4" tint="#2f6f8f" />
    </button>
    <div style="background:#2a2030;border-radius:12px;padding:8px">
      <button gbtQueueRow type="button" title="Harbour" subtitle="Lea Martin" current>
        <gbt-artwork [size]="36" [radius]="4" tint="#7a4e9c" />
      </button>
      <button gbtQueueRow type="button" title="Blue hour" subtitle="Paul Noir">
        <gbt-artwork [size]="36" [radius]="4" tint="#2f6f8f" />
      </button>
    </div>
  </div>`,
})
class Examples {}

describe('LibraryRow', () => {
  it('says which track plays', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const tracks: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('[gbtTrackRow]')]
    expect(tracks.map((track) => track.getAttribute('aria-current'))).toEqual([null, 'true', null])
    expect(tracks[2].querySelector('.gbt-track-row__rank')!.textContent).toBe('1')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
