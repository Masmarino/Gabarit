import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-lit-card',
  template: `<ng-content />`,
  styleUrl: './lit-card.scss',
  host: { '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LitCard {
  color = input<string | null>(null)
}

@Component({
  selector: 'gbt-plan-card',
  imports: [Icon],
  template: `
    <label>
      <input type="radio" [name]="group()" [checked]="chosen()" (change)="choose.emit()" />
      <span class="gbt-plan-card__name">{{ name() }}</span>
      <span class="gbt-plan-card__price">{{ price() }}</span>
      <span class="gbt-plan-card__period">{{ period() }}</span>
      <ng-content />
      <gbt-icon [name]="chosen() ? 'circle-check' : 'circle'" />
    </label>
  `,
  styleUrl: './plan-card.scss',
  host: { '[style.--color]': 'color()', '[class.gbt-plan-card--chosen]': 'chosen()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlanCard {
  name = input.required<string>()
  price = input.required<string>()
  period = input('')
  group = input.required<string>()
  chosen = input(false, { transform: booleanAttribute })
  color = input<string | null>(null)
  choose = output<void>()
}

@Component({
  selector: 'gbt-path-step',
  imports: [Icon],
  template: `
    <span class="gbt-path-step__rail"
      ><span class="gbt-path-step__disc"><ng-content select="[drawing]" /></span
    ></span>
    <span class="gbt-path-step__words">
      <span class="gbt-path-step__title">{{ title() }} <ng-content select="[tag]" /></span>
      <span class="gbt-path-step__detail">{{ detail() }}</span>
    </span>
    @if (state() !== 'ahead') {
      <gbt-icon name="circle-check" />
      <span class="gbt-path-step__told">{{ reachedLabel() }}</span>
    }
  `,
  styleUrl: './path-step.scss',
  host: {
    role: 'listitem',
    '[style.--color]': 'color()',
    '[attr.data-state]': 'state()',
    '[attr.aria-current]': "state() === 'here' ? 'step' : null",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PathStep {
  title = input.required<string>()
  detail = input('')
  state = input<'ahead' | 'reached' | 'here'>('ahead')
  color = input<string | null>(null)
  reachedLabel = input('reached')
}
