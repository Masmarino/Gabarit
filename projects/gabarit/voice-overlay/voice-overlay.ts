import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-voice-overlay-row',
  imports: [Icon],
  template: `
    <span class="gbt-voice-overlay-row__photo"><ng-content /></span>
    <span class="gbt-voice-overlay-row__name">{{ name() }}</span>
    @if (muted()) {
      <gbt-icon name="mic-off" />
      <span class="gbt-voice-overlay-row__muted">{{ mutedLabel() }}</span>
    }
  `,
  styleUrl: './voice-overlay.scss',
  host: { '[class.gbt-voice-overlay-row--speaking]': 'speaking()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VoiceOverlayRow {
  name = input.required<string>()
  speaking = input(false, { transform: booleanAttribute })
  muted = input(false, { transform: booleanAttribute })
  mutedLabel = input('muted')
}
