import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Button } from '@masmarino/gabarit/button'
import { MediaShelf, MediaCard, MediaHeader } from './media-shelf'

@Component({
  imports: [MediaShelf, MediaCard, MediaHeader, Artwork, Button],
  template: `<div style="display:grid;gap:18px;width:420px">
    <gbt-media-header kind="Album" title="Night walk" subtitle="Lea Martin" glow="#7a4e9c"
      ><gbt-artwork cover [size]="150" tint="#7a4e9c" /><gbt-button size="small" text="Play"
    /></gbt-media-header>
    <gbt-media-shelf label="Recently played">
      <button gbtMediaCard type="button" title="Night walk" subtitle="Lea Martin">
        <gbt-artwork tint="#7a4e9c" />
      </button>
      <button
        gbtMediaCard
        type="button"
        title="Blue hour, the complete recordings"
        subtitle="Paul Noir"
      >
        <gbt-artwork tint="#2f6f8f" />
      </button>
      <button gbtMediaCard type="button" title="Harbour" subtitle="Nina Vale">
        <gbt-artwork tint="#8f5a2f" />
      </button>
    </gbt-media-shelf>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MediaShelf)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MediaShelf', () => {
  it('is a named group that the keyboard can scroll', () => {
    const { host } = setup({ label: 'Recently played', margin: 24 })
    expect(host.getAttribute('aria-label')).toBe('Recently played')
    expect(host.tabIndex).toBe(0)
    expect(host.style.getPropertyValue('--margin')).toBe('24px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
