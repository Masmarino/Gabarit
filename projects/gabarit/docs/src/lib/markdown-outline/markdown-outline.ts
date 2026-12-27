import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { RouterLink } from '@angular/router'
import { Panel, type PanelHeadingLevel } from '@masmarino/gabarit/panel'
import { docsLabels } from '../docs-labels'
import type { MarkdownOutlineEntry } from '../markdown-view/markdown-view'

export function hasOutline(entries: readonly MarkdownOutlineEntry[]): boolean {
  return entries.length >= 2
}

@Component({
  selector: 'gbt-markdown-outline',
  imports: [RouterLink, Panel],
  templateUrl: './markdown-outline.html',
  styleUrl: './markdown-outline.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MarkdownOutline {
  entries = input.required<MarkdownOutlineEntry[]>()
  headingLevel = input<PanelHeadingLevel>(2)

  protected readonly labels = docsLabels()
  protected readonly here: readonly string[] = []

  protected goTo(id: string): void {
    const heading = document.getElementById(id)
    if (!heading) {
      return
    }
    const reduceMotion =
      typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches
    heading.scrollIntoView?.({ behavior: reduceMotion ? 'auto' : 'smooth', block: 'start' })
    // Headings are not focusable; -1 lets the next Tab carry on from there.
    heading.setAttribute('tabindex', '-1')
    heading.focus({ preventScroll: true })
  }
}
