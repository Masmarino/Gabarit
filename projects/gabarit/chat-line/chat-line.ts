import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-chat-line',
  template: `
    @if (side() === 'answered') {
      <span class="gbt-chat-line__avatar"><ng-content select="[avatar]" /></span>
    }
    <span class="gbt-chat-line__text"><ng-content /></span>
  `,
  styleUrl: './chat-line.scss',
  host: { '[attr.data-side]': 'side()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatLine {
  side = input<'asked' | 'answered' | 'notice'>('answered')
}
