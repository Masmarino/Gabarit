import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-thread-line',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-thread-line__words">
      <span class="gbt-thread-line__title">{{ title() }}</span>
      @if (detail()) {
        <span class="gbt-thread-line__detail">{{ detail() }}</span>
      }
    </span>
    <ng-content />
  `,
  styleUrl: './thread-line.scss',
  host: { '[class.gbt-thread-line--failed]': 'failed()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ThreadLine {
  icon = input.required<string>()
  title = input.required<string>()
  detail = input('')
  failed = input(false, { transform: booleanAttribute })
}
