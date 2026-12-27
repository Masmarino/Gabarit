import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-option-tile',
  imports: [Icon],
  template: `
    <label>
      <input
        type="radio"
        [name]="name()"
        [checked]="chosen()"
        [disabled]="!!locked()"
        [attr.aria-label]="label()"
        (change)="choose.emit()"
      />
      <span class="gbt-option-tile__face"><ng-content /></span>
      @if (look() === 'tile' || look() === 'pill' || look() === 'row') {
        <span class="gbt-option-tile__label" aria-hidden="true">{{ label() }}</span>
      }
      @if (locked()) {
        <span class="gbt-option-tile__locked">{{ locked() }}</span>
      }
      @if (look() === 'row' && chosen()) {
        <gbt-icon name="check" />
      }
    </label>
  `,
  styleUrl: './option-tile.scss',
  host: {
    '[attr.data-look]': 'look()',
    '[class.gbt-option-tile--chosen]': 'chosen()',
    '[class.gbt-option-tile--locked]': '!!locked()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class OptionTile {
  look = input<'tile' | 'disc' | 'frame' | 'pill' | 'row'>('tile')
  label = input.required<string>()
  name = input.required<string>()
  chosen = input(false, { transform: booleanAttribute })
  /** What the choice asks for; it cannot be chosen until then. */
  locked = input('')
  choose = output<void>()
}
