import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-page-band',
  imports: [Icon],
  template: `
    <span class="gbt-page-band__icon"><gbt-icon [name]="icon()" /></span>
    <span class="gbt-page-band__words">
      <h1>{{ title() }}</h1>
      @if (summary()) {
        <span class="gbt-page-band__summary">{{ summary() }}</span>
      }
    </span>
    <ng-content />
  `,
  styleUrl: './page-band.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PageBand {
  icon = input.required<string>()
  title = input.required<string>()
  summary = input('')
}

@Component({
  selector: 'gbt-window-header',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <span class="gbt-window-header__words">
      <h2>{{ title() }}</h2>
      @if (subtitle()) {
        <span class="gbt-window-header__subtitle">{{ subtitle() }}</span>
      }
    </span>
    <ng-content />
  `,
  styleUrl: './window-header.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class WindowHeader {
  title = input.required<string>()
  subtitle = input('')
  icon = input<string | null>(null)
}
