import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { IconTile } from '@masmarino/gabarit/icon-tile'

@Component({
  selector: 'gbt-invitation-card',
  imports: [IconTile],
  template: `
    <div class="gbt-invitation-card__head">
      <gbt-icon-tile icon="calendar" [size]="36" />
      <div class="gbt-invitation-card__words">
        <h3>{{ title() }}</h3>
        @for (line of lines(); track $index) {
          <span class="gbt-invitation-card__line">{{ line }}</span>
        }
        @if (note()) {
          <span class="gbt-invitation-card__note">{{ note() }}</span>
        }
      </div>
    </div>
    <div class="gbt-invitation-card__answers">
      @if (status()) {
        <span class="gbt-invitation-card__status">{{ status() }}</span>
      }
      <ng-content />
    </div>
  `,
  styleUrl: './invitation-card.scss',
  host: { '[class.gbt-invitation-card--cancelled]': 'cancelled()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InvitationCard {
  title = input.required<string>()
  lines = input<readonly string[]>([])
  note = input('')
  status = input('')
  cancelled = input(false, { transform: booleanAttribute })
}
