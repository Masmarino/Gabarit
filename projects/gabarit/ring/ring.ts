import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-ring',
  template: `<ng-content />`,
  styleUrl: './ring.scss',
  host: { '[style.border-color]': 'color()', '[style.padding.px]': 'gap()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Ring {
  color = input<string | null>(null)
  gap = input(0, { transform: numberAttribute })
}
