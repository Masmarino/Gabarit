import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-color-bar',
  template: ``,
  styleUrl: './color-bar.scss',
  host: {
    'aria-hidden': 'true',
    '[class.gbt-color-bar--edge]': 'edge() !== null',
    '[style.--edge.px]': 'edge()',
    '[style.--color]': 'color()',
    '[style.--glow.px]': 'glow()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorBar {
  color = input('var(--accent)')
  glow = input(0, { transform: numberAttribute })
  /** Pins the bar to the left edge of its positioned parent, this far from its top and bottom. */
  edge = input<number | null>(null)
}
