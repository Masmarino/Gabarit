import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-notice',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span class="gbt-notice__words"><ng-content /></span>
    <ng-content select="[action]" />
  `,
  styleUrl: './notice.scss',
  host: {
    role: 'status',
    '[attr.data-tone]': 'tone()',
    '[class.gbt-notice--small]': 'small()',
    '[class.gbt-notice--bare]': 'bare()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Notice {
  icon = input<string | null>(null)
  tone = input<'info' | 'success' | 'warning' | 'error' | null>(null)
  small = input(false, { transform: booleanAttribute })
  bare = input(false, { transform: booleanAttribute })
}
