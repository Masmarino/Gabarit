import { ElementRef, Injector, afterNextRender } from '@angular/core'

export interface FocusOptions {
  nestedFallback?: string
}

export function focusNow(
  host: ElementRef<HTMLElement>,
  selector: string,
  options?: FocusOptions,
): void {
  const target = host.nativeElement.querySelector<HTMLElement>(selector)
  const element =
    options?.nestedFallback && !target?.matches('input, button')
      ? target?.querySelector<HTMLElement>(options.nestedFallback)
      : target
  element?.focus()
}

/** A thunk is evaluated after render, for a selector not settled at construction. */
export function focusAfterRender(
  host: ElementRef<HTMLElement>,
  injector: Injector,
  selector: string | (() => string),
  options?: FocusOptions,
): void {
  afterNextRender(
    () => focusNow(host, typeof selector === 'function' ? selector() : selector, options),
    {
      injector,
    },
  )
}
