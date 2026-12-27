import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
  output,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-mini-player',
  template: `
    <button type="button" [attr.aria-label]="label()" (click)="opened.emit()">
      <ng-content select="[cover]" />
      <span class="gbt-mini-player__words">
        <span class="gbt-mini-player__title">{{ title() }}</span>
        @if (subtitle()) {
          <span class="gbt-mini-player__subtitle">{{ subtitle() }}</span>
        }
      </span>
    </button>
    <ng-content />
  `,
  styleUrl: './mini-player.scss',
  host: { role: 'group' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MiniPlayer {
  title = input.required<string>()
  subtitle = input('')

  label = input.required<string>()
  opened = output<void>()
}

@Component({
  selector: 'gbt-now-playing',
  template: `
    <div class="gbt-now-playing__body"><ng-content /></div>
    <ng-content select="[foot]" />
  `,
  styleUrl: './now-playing.scss',
  host: { role: 'region', '[attr.aria-label]': 'label()', '[style.--tint]': 'tint()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NowPlaying {
  tint = input('#5a4a6e')
  label = input.required<string>()
}

@Component({
  selector: 'gbt-playing-title',
  template: `
    <ng-content />
    <span class="gbt-playing-title__words">
      <span class="gbt-playing-title__title">{{ title() }}</span>
      @if (subtitle()) {
        <span class="gbt-playing-title__subtitle">{{ subtitle() }}</span>
      }
    </span>
  `,
  styleUrl: './playing-title.scss',
  host: { '[class.gbt-playing-title--compact]': 'compact()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlayingTitle {
  title = input.required<string>()
  subtitle = input('')

  compact = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-scrubber',
  template: `
    <input
      type="range"
      min="0"
      max="1"
      step="0.001"
      [value]="share()"
      [attr.aria-label]="label()"
      [attr.aria-valuetext]="elapsed()"
      [style.--share]="share()"
      (input)="moved($event)"
    />
    <div class="gbt-scrubber__times">
      <span>{{ elapsed() }}</span>
      @if (mark()) {
        <span class="gbt-scrubber__mark">{{ mark() }}</span>
      }
      <span>{{ left() }}</span>
    </div>
  `,
  styleUrl: './scrubber.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Scrubber {
  label = input.required<string>()
  /** From 0 to 1. */
  share = input(0, { transform: numberAttribute })
  elapsed = input('')
  left = input('')
  mark = input('')
  /** From 0 to 1. */
  seek = output<number>()

  protected moved(event: Event) {
    this.seek.emit(Number((event.target as HTMLInputElement).value))
  }
}

@Component({
  selector: 'button[gbtPlayerToggle]',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    @if (note()) {
      <span>{{ note() }}</span>
    }
  `,
  styleUrl: './player-toggle.scss',
  host: { '[attr.aria-pressed]': 'on()', '[class.gbt-player-toggle--on]': 'on()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlayerToggle {
  icon = input.required<string>()
  /** `null` for a button that opens something. */
  on = input<boolean | null>(null)
  note = input('')
}

@Component({
  selector: 'gbt-player-note',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" />
    }
    <ng-content />
  `,
  styleUrl: './player-note.scss',
  host: { '[class.gbt-player-note--lit]': '!!icon()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlayerNote {
  icon = input<string | null>(null)
}
