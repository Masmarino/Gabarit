import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtTextLink], a[gbtTextLink]',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <ng-content />
  `,
  styleUrl: './text-link.scss',
  host: {
    class: 'gbt-text-link',
    '[class.gbt-text-link--strong]': 'strong()',
    '[class.gbt-text-link--boxed]': 'boxed()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TextLink {
  icon = input<string | null>(null)
  strong = input(false, { transform: booleanAttribute })
  boxed = input(false, { transform: booleanAttribute })
}
