import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { Artwork } from './artwork'

@Component({
  imports: [Artwork],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <gbt-artwork size="96" />
    <gbt-artwork size="96" tint="#a3452c" />
    <gbt-artwork size="96" tint="#2d6f8f" [round]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(Artwork)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('Artwork', () => {
  it('shows its picture, else its drawing, else an icon', () => {
    const { fixture, host } = setup()
    expect(host.querySelector('gbt-icon')).not.toBeNull()
    fixture.componentRef.setInput('tint', 'red')
    fixture.detectChanges()
    expect(host.querySelector('svg circle')).not.toBeNull()
    fixture.componentRef.setInput('picture', 'data:,')
    fixture.componentRef.setInput('label', 'The cover')
    fixture.detectChanges()
    expect(host.querySelector('img')!.alt).toBe('The cover')
  })

  it('is a disc for an artist', () => {
    expect(setup({ size: 80, round: true }).host.style.borderRadius).toBe('40px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
