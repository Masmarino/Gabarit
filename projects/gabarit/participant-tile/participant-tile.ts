import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-participant-tile',
  imports: [Icon],
  template: `
    <ng-content />
    @if (sharing()) {
      <span class="gbt-participant-tile__sharing"><gbt-icon name="monitor" /></span>
    }
    <span class="gbt-participant-tile__name">
      @for (state of states(); track state) {
        <gbt-icon [name]="state" />
      }
      <span>{{ name() }}</span>
    </span>
    @if (said()) {
      <span class="gbt-participant-tile__said">{{ said() }}</span>
    }
  `,
  styleUrl: './participant-tile.scss',
  host: {
    role: 'group',
    '[attr.aria-label]': 'name()',
    '[class.gbt-participant-tile--speaking]': 'speaking()',
    '[class.gbt-participant-tile--compact]': 'compact()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ParticipantTile {
  name = input.required<string>()
  states = input<readonly string[]>([])
  /** `states` in words, for a screen reader. */
  said = input('')
  speaking = input(false, { transform: booleanAttribute })
  sharing = input(false, { transform: booleanAttribute })
  compact = input(false, { transform: booleanAttribute })
}
