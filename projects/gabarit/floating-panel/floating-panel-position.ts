import { DOCUMENT, DestroyRef, inject } from '@angular/core'

const GAP = 6

export interface FloatingPanelAnchor {
  rect: DOMRect
  bottom: number
  left: number
}

export function floatingPanelAnchor(
  open: boolean,
  trigger: HTMLElement | null,
  anchorBottom?: (rect: DOMRect) => number,
): FloatingPanelAnchor | null {
  if (!open || !trigger) {
    return null
  }
  const rect = trigger.getBoundingClientRect()
  return {
    rect,
    bottom: (anchorBottom ? anchorBottom(rect) : rect.bottom) + GAP,
    left: rect.left,
  }
}

/** Scroll events do not bubble, hence the window's capture phase. Call it in an injection context. */
export function followPageScroll(follow: () => void): void {
  const view = inject(DOCUMENT).defaultView
  if (!view) {
    return
  }
  const listener = () => follow()
  view.addEventListener('scroll', listener, { capture: true, passive: true })
  inject(DestroyRef).onDestroy(() =>
    view.removeEventListener('scroll', listener, { capture: true }),
  )
}
