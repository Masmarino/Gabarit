import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtMenuRow], a[gbtMenuRow]',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon class="gbt-menu-row__icon" [name]="name" />
    }
    <span class="gbt-menu-row__title"><ng-content /></span>
    @if (value()) {
      <span class="gbt-menu-row__value">{{ value() }}</span>
    }
    <gbt-icon class="gbt-menu-row__end" name="chevron-right" />
  `,
  styleUrl: './menu-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MenuRow {
  icon = input<string | null>(null)
  value = input('')
}
