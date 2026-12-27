import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtFloatingPill]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" /><ng-content />`,
  styleUrl: './floating-pill.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FloatingPill {
  icon = input('arrow-down')
}

@Component({
  selector: 'button[gbtBarPill], a[gbtBarPill]',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" /><ng-content />`,
  styleUrl: './bar-pill.scss',
  host: {
    '[style.background-color]': 'color()',
    '[style.color]': "color() ? '#fff' : null",
    '[class.gbt-bar-pill--large]': 'large()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BarPill {
  icon = input.required<string>()
  color = input<string | null>(null)
  large = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtBackButton], a[gbtBackButton]',
  imports: [Icon],
  template: `<gbt-icon name="chevron-left" /><ng-content />`,
  styleUrl: './back-button.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BackButton {}
