import { ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-soundboard',
  template: `
    <ng-content />
    @if (empty()) {
      <p>{{ empty() }}</p>
    }
  `,
  styleUrl: './soundboard.scss',
  host: { role: 'group', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Soundboard {
  label = input.required<string>()
  empty = input('')
}

@Component({
  selector: 'button[gbtSoundTile]',
  template: `
    <span class="gbt-sound-tile__picture" aria-hidden="true"><ng-content /></span>
    <span class="gbt-sound-tile__name">{{ name() }}</span>
  `,
  styleUrl: './sound-tile.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SoundTile {
  name = input.required<string>()
}

@Component({
  selector: 'gbt-sound-section',
  template: `<ng-content />`,
  styleUrl: './sound-section.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SoundSection {}

@Component({
  selector: 'button[gbtOffer]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span><ng-content /></span>
  `,
  styleUrl: './offer.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Offer {
  icon = input('sparkles')
}
