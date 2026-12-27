import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ImageCropper } from './image-cropper'

@Component({
  imports: [ImageCropper],
  template: `<gbt-image-cropper
    picture="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 30'%3E%3Crect width='40' height='30' fill='%234b6d8c'/%3E%3Ccircle cx='28' cy='9' r='4' fill='%23f0c070'/%3E%3Cpath d='M0 30 14 12l9 11 5-6 12 13z' fill='%23263a4a'/%3E%3C/svg%3E"
    [shown]="{ x: -60, y: 0, width: 347, height: 260 }"
    label="Move with the arrows, zoom with plus and minus"
  />`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ImageCropper)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ImageCropper', () => {
  it('says how far one drags it, and by keyboard too', () => {
    const { fixture, host } = setup({
      picture: '/me.jpg',
      shown: { x: 0, y: 0, width: 300, height: 300 },
      label: 'Move with the arrows',
    })
    const moved = vi.fn()
    const zoomed = vi.fn()
    fixture.componentInstance.moved.subscribe(moved)
    fixture.componentInstance.zoomed.subscribe(zoomed)
    host.dispatchEvent(new MouseEvent('pointermove', { clientX: 5, clientY: 5 }))
    expect(moved).not.toHaveBeenCalled()
    host.dispatchEvent(new MouseEvent('pointerdown', { clientX: 10, clientY: 10 }))
    host.dispatchEvent(new MouseEvent('pointermove', { clientX: 16, clientY: 7 }))
    host.dispatchEvent(new MouseEvent('pointerup'))
    host.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowLeft' }))
    host.dispatchEvent(new KeyboardEvent('keydown', { key: '+' }))
    expect(moved.mock.calls).toEqual([[{ x: 6, y: -3 }], [{ x: -4, y: 0 }]])
    expect(zoomed).toHaveBeenCalledWith(1.1)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
