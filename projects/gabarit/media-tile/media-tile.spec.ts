import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { MediaTile } from './media-tile'

@Component({
  imports: [MediaTile],
  template: `<div style="display:grid;gap:12px">
    <gbt-media-tile
      [width]="260"
      [height]="170"
      [shades]="['#c98f5a', '#5a3f6e']"
      label="A sunset"
    />
    <gbt-media-tile [width]="260" [height]="150" video caption="1:24" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MediaTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MediaTile', () => {
  it('keeps the shape of the picture before it is there', () => {
    const { host } = setup({ width: 300, height: 200, picture: '/sea.jpg', label: 'The sea' })
    expect(host.style.width).toBe('300px')
    expect(host.querySelector('img')!.alt).toBe('The sea')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
