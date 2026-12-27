import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtLibraryRow]',
  imports: [Icon],
  template: `
    <gbt-icon class="gbt-library-row__icon" [name]="icon()" />
    <span class="gbt-library-row__title">{{ title() }}</span>
    <gbt-icon class="gbt-library-row__chevron" name="chevron-right" />
  `,
  styleUrl: './library-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LibraryRow {
  title = input.required<string>()
  icon = input.required<string>()
}

@Component({
  selector: 'button[gbtMediaRow]',
  imports: [Icon],
  template: `
    <ng-content />
    <span class="gbt-media-row__words">
      <span class="gbt-media-row__title">{{ title() }}</span>
      @if (subtitle()) {
        <span class="gbt-media-row__subtitle">{{ subtitle() }}</span>
      }
    </span>
    <gbt-icon class="gbt-media-row__chevron" name="chevron-right" />
  `,
  styleUrl: './media-row.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaRow {
  title = input.required<string>()
  subtitle = input('')
}

@Component({
  selector: 'button[gbtTrackRow]',
  imports: [Icon],
  template: `
    <span class="gbt-track-row__head">
      <ng-content />
      @if (number()) {
        <span class="gbt-track-row__number">{{ number() }}</span>
      }
      <gbt-icon class="gbt-track-row__sign" [name]="playing() ? 'volume' : 'play'" />
      @if (rank()) {
        <span class="gbt-track-row__rank">{{ rank() }}</span>
      }
    </span>
    <span class="gbt-track-row__words">
      <span class="gbt-track-row__title">{{ title() }}</span>
      @if (subtitle()) {
        <span class="gbt-track-row__subtitle">{{ subtitle() }}</span>
      }
    </span>
    <span class="gbt-track-row__duration">{{ duration() }}</span>
  `,
  styleUrl: './track-row.scss',
  host: {
    '[class.gbt-track-row--playing]': 'playing()',
    '[class.gbt-track-row--numbered]': '!!number()',
    '[attr.aria-current]': "playing() ? 'true' : null",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class TrackRow {
  title = input.required<string>()
  subtitle = input('')

  number = input('')
  rank = input('')
  duration = input('')
  playing = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'button[gbtQueueRow]',
  imports: [Icon],
  template: `
    <ng-content />
    <span class="gbt-queue-row__words">
      <span class="gbt-queue-row__title">{{ title() }}</span>
      @if (subtitle()) {
        <span class="gbt-queue-row__subtitle">{{ subtitle() }}</span>
      }
    </span>
    @if (current()) {
      <gbt-icon name="volume" />
    }
  `,
  styleUrl: './queue-row.scss',
  host: {
    '[class.gbt-queue-row--current]': 'current()',
    '[attr.aria-current]': "current() ? 'true' : null",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class QueueRow {
  title = input.required<string>()
  subtitle = input('')

  current = input(false, { transform: booleanAttribute })
}
