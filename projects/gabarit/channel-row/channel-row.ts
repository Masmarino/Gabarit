import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtChannelRow], a[gbtChannelRow]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-channel-row__title">{{ title() }}</span>
    <ng-content />
  `,
  styleUrl: './channel-row.scss',
  host: {
    '[attr.aria-current]': "selected() ? 'true' : null",
    '[class.gbt-channel-row--selected]': 'selected()',
    '[class.gbt-channel-row--news]': 'news()',
    '[class.gbt-channel-row--faded]': 'faded()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChannelRow {
  title = input.required<string>()
  icon = input('hash')
  selected = input(false, { transform: booleanAttribute })
  news = input(false, { transform: booleanAttribute })
  faded = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-voice-presence-row',
  imports: [Icon],
  template: `
    <span class="gbt-voice-presence-row__photo"><ng-content /></span>
    <span class="gbt-voice-presence-row__name">{{ name() }}</span>
    @if (muted()) {
      <gbt-icon name="mic-off" class="gbt-voice-presence-row__cut" />
      <span class="gbt-voice-presence-row__told">{{ mutedLabel() }}</span>
    }
    <ng-content select="[marks]" />
  `,
  styleUrl: './voice-presence-row.scss',
  host: {
    '[class.gbt-voice-presence-row--speaking]': 'speaking()',
    '[class.gbt-voice-presence-row--live]': 'live()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VoicePresenceRow {
  name = input.required<string>()
  speaking = input(false, { transform: booleanAttribute })
  live = input(false, { transform: booleanAttribute })
  muted = input(false, { transform: booleanAttribute })
  mutedLabel = input('muted')
}
