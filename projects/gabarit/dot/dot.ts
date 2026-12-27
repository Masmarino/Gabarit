import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-dot',
  template: ``,
  styleUrl: './dot.scss',
  host: {
    'aria-hidden': 'true',
    '[style.--size.px]': 'size()',
    '[style.--color]': 'color()',
    '[style.--glow.px]': 'glow()',
    '[style.--rim.px]': 'rim()',
    '[style.--rim-color]': 'rimColor()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Dot {
  size = input(8, { transform: numberAttribute })
  color = input('var(--accent)')
  glow = input(0, { transform: numberAttribute })
  rim = input(0, { transform: numberAttribute })
  rimColor = input('var(--bg-principal)')
}
