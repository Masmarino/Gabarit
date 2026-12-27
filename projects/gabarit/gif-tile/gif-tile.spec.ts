import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { GifTile } from './gif-tile'

@Component({
  imports: [GifTile],
  template: `<div style="display:flex;gap:1rem">
    <gbt-gif-tile width="160" height="100" />
    <gbt-gif-tile width="160" height="100" missing="This GIF is no longer available" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(GifTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('GifTile', () => {
  it('shows the picture, or says why not', () => {
    const { fixture, host } = setup({ picture: 'data:,', label: 'A cat falls' })
    expect(host.querySelector('img')!.alt).toBe('A cat falls')
    fixture.componentRef.setInput('missing', 'Gone')
    fixture.detectChanges()
    expect(host.querySelector('img')).toBeNull()
    expect(host.textContent!.trim()).toBe('Gone')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
