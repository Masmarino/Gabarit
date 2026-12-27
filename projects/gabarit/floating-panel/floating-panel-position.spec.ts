import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { floatingPanelAnchor, followPageScroll, placePopup } from './floating-panel-position'

function trigger(rect: Partial<DOMRect>): HTMLElement {
  const el = document.createElement('button')
  el.getBoundingClientRect = () => ({
    top: 0,
    bottom: 0,
    left: 0,
    right: 0,
    width: 0,
    height: 0,
    x: 0,
    y: 0,
    toJSON: () => ({}),
    ...rect,
  })
  return el
}

describe('floatingPanelAnchor', () => {
  it('resolves nothing while closed, even with a trigger in the DOM', () => {
    expect(floatingPanelAnchor(false, trigger({ bottom: 100, left: 10 }))).toBeNull()
  })

  it("resolves nothing while open if the trigger isn't in the DOM yet", () => {
    expect(floatingPanelAnchor(true, null)).toBeNull()
  })

  it("anchors 6px below the trigger's bottom edge, at its left edge, by default", () => {
    const anchor = floatingPanelAnchor(true, trigger({ bottom: 100, left: 10, width: 200 }))
    expect(anchor).toEqual({
      rect: expect.objectContaining({ bottom: 100, left: 10, width: 200 }),
      bottom: 106,
      left: 10,
    })
  })

  it('extends the anchor past the trigger when anchorBottom says to', () => {
    const anchor = floatingPanelAnchor(true, trigger({ bottom: 40, left: 10 }), () => 100)
    expect(anchor?.bottom).toBe(106)
  })

  it("keeps the trigger's own bottom edge when anchorBottom returns something smaller", () => {
    const anchor = floatingPanelAnchor(true, trigger({ bottom: 100, left: 10 }), (rect) =>
      Math.max(rect.bottom, 40),
    )
    expect(anchor?.bottom).toBe(106)
  })
})

describe('followPageScroll', () => {
  @Component({ template: '' })
  class Panel {
    follows = 0
    constructor() {
      followPageScroll(() => this.follows++)
    }
  }

  it("follows the window's scroll, and a scrolling container's, whose scroll events don't bubble", () => {
    const fixture = TestBed.createComponent(Panel)
    const sheet = document.body.appendChild(document.createElement('main'))

    window.dispatchEvent(new Event('scroll'))
    document.dispatchEvent(new Event('scroll'))
    sheet.dispatchEvent(new Event('scroll', { bubbles: false }))

    expect(fixture.componentInstance.follows).toBe(3)
    sheet.remove()
  })

  it('stops with its component', () => {
    const fixture = TestBed.createComponent(Panel)
    const panel = fixture.componentInstance
    fixture.destroy()

    document.body.dispatchEvent(new Event('scroll', { bubbles: false }))

    expect(panel.follows).toBe(0)
  })
})

describe('placePopup', () => {
  const at = (rect: Partial<DOMRect>) => trigger(rect).getBoundingClientRect()
  const panel = (offsetWidth: number, offsetHeight: number) =>
    ({ offsetWidth, offsetHeight }) as HTMLElement

  it('opens below the trigger, on the side asked for', () => {
    const rect = at({ top: 20, bottom: 50, left: 100, right: 400 })
    expect(placePopup(rect, 'start', panel(200, 100))).toEqual({
      top: '56px',
      left: '100px',
      right: null,
    })
    expect(placePopup(rect, 'end', panel(200, 100))).toEqual({
      top: '56px',
      left: null,
      right: `${window.innerWidth - 400}px`,
    })
  })

  it('opens above the trigger at the bottom of the window', () => {
    const bottom = window.innerHeight - 10
    const rect = at({ top: bottom - 30, bottom, left: 100, right: 200 })
    expect(placePopup(rect, 'start', panel(200, 100)).top).toBe(`${bottom - 30 - 6 - 100}px`)
  })

  it('stays within the sides of the window', () => {
    const rect = at({ top: 20, bottom: 50, left: 180, right: 220 })
    expect(placePopup(rect, 'end', panel(300, 100)).left).toBe('8px')
    const right = window.innerWidth - 10
    expect(placePopup(at({ left: right - 30, right }), 'start', panel(300, 100)).left).toBe(
      `${window.innerWidth - 8 - 300}px`,
    )
  })
})
