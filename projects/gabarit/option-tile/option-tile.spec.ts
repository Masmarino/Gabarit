import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Disc } from '@masmarino/gabarit/disc'
import { OptionTile } from './option-tile'

@Component({
  imports: [OptionTile, Artwork, Disc],
  template: `<div
    role="radiogroup"
    aria-label="Look"
    style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;width:400px"
  >
    <gbt-option-tile name="look" label="Sea" [chosen]="true"
      ><gbt-artwork [size]="64" label=""
    /></gbt-option-tile>
    <gbt-option-tile name="look" label="Gold" locked="With the subscription"
      ><gbt-artwork [size]="64" label=""
    /></gbt-option-tile>
    <gbt-option-tile name="look" look="disc" label="Red" [chosen]="true"
      ><gbt-disc size="28" color="#a63d2f"
    /></gbt-option-tile>
    <gbt-option-tile name="look" look="disc" label="Green"
      ><gbt-disc size="28" color="#2a6b4f"
    /></gbt-option-tile>
    <gbt-option-tile name="look" look="pill" label="Mono" [chosen]="true" />
    <gbt-option-tile name="look" look="row" label="Always" [chosen]="true" style="width:100%" />
  </div>`,
})
class Examples {}

describe('OptionTile', () => {
  it('is a native choice of a group', () => {
    const fixture = TestBed.createComponent(OptionTile)
    fixture.componentRef.setInput('label', 'Sea')
    fixture.componentRef.setInput('name', 'look')
    const chosen = vi.fn()
    fixture.componentInstance.choose.subscribe(chosen)
    fixture.detectChanges()
    const radio: HTMLInputElement = fixture.nativeElement.querySelector('input[type=radio]')
    expect(radio.getAttribute('aria-label')).toBe('Sea')
    radio.click()
    expect(chosen).toHaveBeenCalledOnce()
    fixture.componentRef.setInput('locked', 'With the subscription')
    fixture.detectChanges()
    expect(radio.disabled).toBe(true)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
