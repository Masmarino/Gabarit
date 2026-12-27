import { type ElementRef, effect } from '@angular/core'

/** Asks for a confirmation before the page is left, while `unsaved` is true. Call it in an injection context. */
export function warnBeforeLeaving(host: ElementRef<HTMLElement>, unsaved: () => boolean): void {
  effect((onCleanup) => {
    if (!unsaved()) {
      return
    }
    const view = host.nativeElement.ownerDocument.defaultView
    const warn = (event: BeforeUnloadEvent) => {
      event.preventDefault()
      event.returnValue = ''
    }
    view?.addEventListener('beforeunload', warn)
    onCleanup(() => view?.removeEventListener('beforeunload', warn))
  })
}
