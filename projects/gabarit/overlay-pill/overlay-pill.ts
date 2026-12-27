import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-overlay-pill',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" [style.color]="iconColor()" />
    }
    @if (label()) {
      <span class="gbt-overlay-pill__name">{{ label() }}</span>
    }
    <ng-content />
  `,
  styleUrl: './overlay-pill.scss',
  host: { '[attr.data-size]': 'size()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OverlayPill {
  label = input('')
  icon = input<string | null>(null)
  iconColor = input<string | null>(null)
  size = input<'compact' | 'regular' | 'bar'>('regular')
}
