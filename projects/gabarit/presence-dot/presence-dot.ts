import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

export type Presence = 'online' | 'away' | 'busy' | 'offline'

@Component({
  selector: 'gbt-presence-dot',
  template: `
    @for (state of [presence()]; track state) {
      <i [attr.data-presence]="state"></i>
    }
  `,
  styleUrl: './presence-dot.scss',
  host: {
    '[attr.role]': "label() ? 'img' : null",
    '[attr.aria-label]': 'label() || null',
    '[attr.aria-hidden]': 'label() ? null : true',
    '[style.--size.px]': 'size()',
    '[style.--ground]': 'ground()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PresenceDot {
  presence = input.required<Presence>()
  label = input('')
  size = input(12, { transform: numberAttribute })
  ground = input<string | null>(null)
}
