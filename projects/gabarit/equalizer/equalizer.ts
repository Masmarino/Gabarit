import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-equalizer',
  template: `<i></i><i></i><i></i>`,
  styleUrl: './equalizer.scss',
  host: {
    'aria-hidden': 'true',
    '[style.--color]': 'color()',
    '[class.gbt-equalizer--paused]': 'paused()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Equalizer {
  color = input('var(--accent)')
  paused = input(false, { transform: booleanAttribute })
}
