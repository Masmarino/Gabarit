import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtSidebarRow], a[gbtSidebarRow]',
  imports: [Icon],
  template: `
    <span class="gbt-sidebar-row__icon" [style.color]="iconColor()">
      @if (icon(); as name) {
        <gbt-icon [name]="name" />
      }
      <ng-content select="[leading]" />
    </span>
    <span class="gbt-sidebar-row__words">
      <span class="gbt-sidebar-row__title">{{ title() }}</span>
      @if (subtitle()) {
        <span class="gbt-sidebar-row__subtitle">{{ subtitle() }}</span>
      }
    </span>
    @if (detail()) {
      <span class="gbt-sidebar-row__detail">{{ detail() }}</span>
    }
    <ng-content />
    @if (warning()) {
      <span class="gbt-sidebar-row__warning"></span>
      <span class="gbt-sidebar-row__told">{{ warning() }}</span>
    }
  `,
  styleUrl: './sidebar-row.scss',
  host: {
    '[attr.aria-current]': "current() ? 'page' : null",
    '[class.gbt-sidebar-row--current]': 'current()',
    '[style.padding-inline-start.px]': '10 + indent()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SidebarRow {
  title = input.required<string>()
  icon = input<string | null>(null)
  iconColor = input<string | null>(null)
  subtitle = input('')
  detail = input('')
  current = input(false, { transform: booleanAttribute })
  indent = input(0, { transform: numberAttribute })
  warning = input('')
}
