import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { MentionCount } from '@masmarino/gabarit/mention-count'
import { Dock, DockTile, DockButton, DockSeparator } from './dock'

@Component({
  imports: [Dock, DockTile, DockButton, DockSeparator, Artwork, MentionCount],
  template: `<gbt-dock label="Communities">
    <button gbtDockTile type="button" aria-label="Marmots" [current]="true">
      <gbt-artwork [size]="30" [radius]="10" label="" />
    </button>
    <button gbtDockTile type="button" aria-label="Readers, 2 mentions" [news]="true">
      <gbt-artwork [size]="30" [radius]="10" label="" /><gbt-mention-count corner [count]="2" />
    </button>
    <button gbtDockTile type="button" aria-label="Cooks" drop="into">
      <gbt-artwork [size]="30" [radius]="10" label="" />
    </button>
    <gbt-dock-separator />
    <button gbtDockButton type="button" icon="plus" aria-label="Join a community"></button>
  </gbt-dock>`,
})
class Examples {}

describe('Dock', () => {
  it('marks the open tile, the one with something new, and where a drop goes', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const tiles: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button[gbtDockTile]')]
    expect(tiles[0].getAttribute('aria-current')).toBe('page')
    expect(tiles[1].classList).toContain('gbt-dock-tile--news')
    expect(tiles[2].dataset['drop']).toBe('into')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
