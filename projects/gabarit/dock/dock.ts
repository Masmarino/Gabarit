import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-dock',
  template: `<ng-content />`,
  styleUrl: './dock.scss',
  host: { role: 'navigation', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Dock {
  label = input.required<string>()
}

@Component({
  selector: 'button[gbtDockTile], a[gbtDockTile]',
  template: `
    <span class="gbt-dock-tile__face"><ng-content /></span>
    <span class="gbt-dock-tile__corner"><ng-content select="[corner]" /></span>
    <span class="gbt-dock-tile__mark"></span>
  `,
  styleUrl: './dock-tile.scss',
  host: {
    '[attr.aria-current]': "current() ? 'page' : null",
    '[class.gbt-dock-tile--current]': 'current()',
    '[class.gbt-dock-tile--news]': 'news()',
    '[attr.data-drop]': 'drop()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DockTile {
  current = input(false, { transform: booleanAttribute })
  news = input(false, { transform: booleanAttribute })
  drop = input<'before' | 'after' | 'into' | null>(null)
}

@Component({
  selector: 'button[gbtDockButton]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" />`,
  styleUrl: './dock-button.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DockButton {
  icon = input.required<string>()
}

@Component({
  selector: 'gbt-dock-separator',
  template: ``,
  styleUrl: './dock-separator.scss',
  host: { 'aria-hidden': 'true' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DockSeparator {}
