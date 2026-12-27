import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-content-gate',
  template: `
    <div class="gbt-content-gate__card">
      <span class="gbt-content-gate__mark" aria-hidden="true">{{ mark() }}</span>
      <h2>{{ title() }}</h2>
      <p>{{ message() }}</p>
      <ng-content />
    </div>
  `,
  styleUrl: './content-gate.scss',
  host: { role: 'region', '[attr.aria-label]': 'title()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ContentGate {
  mark = input.required<string>()
  title = input.required<string>()
  message = input('')
}

@Component({
  selector: 'gbt-welcome-card',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-welcome-card__words">
      <span class="gbt-welcome-card__title">{{ title() }}</span>
      <span class="gbt-welcome-card__message">{{ message() }}</span>
    </span>
    <ng-content />
  `,
  styleUrl: './welcome-card.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class WelcomeCard {
  icon = input('smile')
  title = input.required<string>()
  message = input('')
}
