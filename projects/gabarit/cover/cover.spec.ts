import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Cover, Plinth } from './cover'

@Component({
  imports: [Cover, Plinth, Artwork],
  template: `<div style="width:320px">
    <gbt-cover color="linear-gradient(120deg, #4b6d8c, #7a4e9c)" raised />
    <gbt-plinth style="margin:-24px 0 0 14px;position:relative"
      ><gbt-artwork [size]="48" [radius]="10" tint="#8f5a2f"
    /></gbt-plinth>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Cover)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Cover', () => {
  it('takes its height, and rounds only its top when it goes on', () => {
    const { host } = setup({ height: 120, top: true })
    expect(host.style.height).toBe('120px')
    expect(host.classList).toContain('gbt-cover--top')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
