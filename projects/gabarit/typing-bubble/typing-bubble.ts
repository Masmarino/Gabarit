import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { TypingDots } from '@masmarino/gabarit/typing-dots'

@Component({
  selector: 'gbt-typing-bubble',
  imports: [TypingDots],
  template: `<gbt-typing-dots [label]="label()" [bubble]="true" />`,
  styleUrl: './typing-bubble.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TypingBubble {
  label = input.required<string>()
}
