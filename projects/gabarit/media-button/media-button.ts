import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtMediaButton]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" [style.font-size.px]="iconSize() / 1.25" />`,
  styleUrl: './media-button.scss',
  host: {
    '[attr.aria-label]': 'label()',
    '[attr.title]': 'label()',
    '[attr.role]': "toggled() === null ? null : 'switch'",
    '[attr.aria-checked]': 'toggled()',
    '[class.gbt-media-button--ground]': '!!ground()',
    '[style.--size.px]': 'size()',
    '[style.--radius.px]': 'radius()',
    '[style.--ground]': 'ground()',
    '[style.color]': 'ink()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaButton {
  icon = input.required<string>()
  // eslint-disable-next-line @angular-eslint/no-input-rename -- the native attribute, so that it is never forgotten
  label = input.required<string>({ alias: 'aria-label' })
  size = input(36, { transform: numberAttribute })
  iconSize = input(15, { transform: numberAttribute })
  radius = input<number | null>(null)
  ground = input<string | null>(null)
  ink = input<string | null>(null)
  toggled = input<boolean | null>(null)
}
