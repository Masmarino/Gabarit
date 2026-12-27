import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-drag-preview',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span><ng-content /></span>
  `,
  styleUrl: './drag-preview.scss',
  host: {
    'aria-hidden': 'true',
    '[style.--tint]': 'tint()',
    '[class.gbt-drag-preview--tinted]': '!!tint()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DragPreview {
  icon = input<string | null>(null)
  tint = input<string | null>(null)
}
