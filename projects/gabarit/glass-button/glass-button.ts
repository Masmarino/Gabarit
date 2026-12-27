import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtGlassButton], a[gbtGlassButton]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" [style.font-size.px]="size() * 0.4" />`,
  styleUrl: './glass-button.scss',
  host: { '[attr.aria-label]': 'label()', '[style.--size.px]': 'size()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GlassButton {
  icon = input.required<string>()
  // eslint-disable-next-line @angular-eslint/no-input-rename -- the native attribute, so that it is never forgotten
  label = input.required<string>({ alias: 'aria-label' })
  size = input(34, { transform: numberAttribute })
}
