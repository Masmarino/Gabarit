import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-typing-dots',
  template: `<i></i><i></i><i></i>`,
  styleUrl: './typing-dots.scss',
  host: {
    role: 'status',
    '[attr.aria-label]': 'label()',
    '[class.gbt-typing-dots--bubble]': 'bubble()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TypingDots {
  label = input.required<string>()
  bubble = input(false, { transform: booleanAttribute })
}
