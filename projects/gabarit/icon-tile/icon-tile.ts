import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-icon-tile',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" [style.font-size.px]="(iconSize() ?? size() / 2) / 1.25" />
    } @else {
      <span class="gbt-icon-tile__figure">{{ text() }}</span>
    }
  `,
  styleUrl: './icon-tile.scss',
  host: {
    '[style.--size.px]': 'size()',
    '[style.--radius.px]': 'radius()',
    '[style.--tint]': 'tint()',
    '[style.--ground]': 'ground()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class IconTile {
  icon = input<string | null>(null)
  text = input('')
  size = input(32, { transform: numberAttribute })
  iconSize = input<number | null>(null)
  radius = input<number | null>(null)
  tint = input<string | null>(null)
  ground = input<string | null>(null)
}
