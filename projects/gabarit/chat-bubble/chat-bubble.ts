import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
  output,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { Waveform } from '@masmarino/gabarit/waveform'

export type BubbleSide = 'mine' | 'other' | 'named'

@Component({
  selector: 'gbt-chat-bubble',
  template: `<ng-content />`,
  styleUrl: './chat-bubble.scss',
  host: {
    '[attr.data-side]': 'side()',
    '[class.gbt-chat-bubble--last]': 'last()',
    '[class.gbt-chat-bubble--faded]': 'faded()',
    '[style.--color]': 'color()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ChatBubble {
  side = input<BubbleSide>('other')
  color = input<string | null>(null)
  last = input(false, { transform: booleanAttribute })
  faded = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-bubble-item',
  template: `
    <ng-content />
    <span class="gbt-bubble-item__words">
      <span class="gbt-bubble-item__title">{{ title() }}</span>
      <span class="gbt-bubble-item__detail">{{ detail() }}</span>
    </span>
  `,
  styleUrl: './bubble-item.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class BubbleItem {
  title = input.required<string>()
  detail = input('')
}

@Component({
  selector: 'gbt-voice-note',
  imports: [Icon, Waveform],
  template: `
    <button
      type="button"
      class="gbt-voice-note__play"
      [attr.aria-label]="playing() ? pauseLabel() : playLabel()"
      (click)="pressed.emit()"
    >
      <gbt-icon [name]="playing() ? 'pause' : 'play'" />
    </button>
    <gbt-waveform
      [levels]="levels()"
      [count]="count()"
      [progress]="progress()"
      color="currentColor"
    />
    <span class="gbt-voice-note__time">{{ time() }}</span>
  `,
  styleUrl: './voice-note.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class VoiceNote {
  /** From 0 to 1. */
  levels = input<readonly number[]>([])
  count = input(32, { transform: numberAttribute })
  /** From 0 to 1. */
  progress = input(0, { transform: numberAttribute })
  time = input('')
  playing = input(false, { transform: booleanAttribute })
  playLabel = input('Play')
  pauseLabel = input('Pause')
  pressed = output<void>()
}

@Component({
  selector: 'gbt-link-preview',
  template: `
    <span class="gbt-link-preview__title">{{ title() }}</span>
    @if (summary()) {
      <span class="gbt-link-preview__summary">{{ summary() }}</span>
    }
    <span class="gbt-link-preview__site">{{ site() }}</span>
  `,
  styleUrl: './link-preview.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LinkPreview {
  title = input.required<string>()
  summary = input('')
  site = input('')
}
