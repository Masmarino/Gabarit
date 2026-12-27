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

export interface PopupPosition {
  top: string
  left: string | null
  right: string | null
}

const MARGIN = 8

/** Below the trigger, or above when the panel would leave the window; never past its sides. */
export function placePopup(
  trigger: DOMRect,
  align: 'start' | 'end',
  panel: HTMLElement | undefined,
): PopupPosition {
  const { innerWidth, innerHeight } = window
  const width = panel?.offsetWidth ?? 0
  const height = panel?.offsetHeight ?? 0
  const above = trigger.top - GAP - height
  const leavesBelow = trigger.bottom + GAP + height > innerHeight - MARGIN
  const top = `${leavesBelow && height > 0 && above >= MARGIN ? above : trigger.bottom + GAP}px`
  if (align === 'end' && (width === 0 || trigger.right - width >= MARGIN)) {
    return { top, left: null, right: `${innerWidth - trigger.right}px` }
  }
  const start = align === 'end' ? MARGIN : trigger.left
  const furthest = innerWidth - MARGIN - width
  const left = width > 0 ? Math.max(MARGIN, Math.min(start, furthest)) : start
  return { top, left: `${left}px`, right: null }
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
