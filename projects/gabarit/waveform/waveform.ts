import { ChangeDetectionStrategy, Component, computed, input, numberAttribute } from '@angular/core'

/** Keeps the loudest level of each part; a pattern when the levels are lost. */
export function reduceLevels(levels: readonly number[], count: number): number[] {
  return Array.from({ length: count }, (_, i) => {
    if (levels.length === 0) {
      return (Math.abs(Math.sin(i * 1.7)) * 14 + Math.abs(Math.cos(i * 0.6)) * 5 + 2) / 21
    }
    const from = Math.min(Math.floor((i * levels.length) / count), levels.length - 1)
    const to = Math.max(Math.floor(((i + 1) * levels.length) / count), from + 1)
    return Math.max(0, ...levels.slice(from, to))
  })
}

@Component({
  selector: 'gbt-waveform',
  template: `
    @for (bar of bars(); track $index) {
      <i [class.gbt-waveform__played]="bar.played" [style.height.px]="bar.height"></i>
    }
  `,
  styleUrl: './waveform.scss',
  host: { 'aria-hidden': 'true', '[style.height.px]': 'height()', '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Waveform {
  /** From 0 to 1; empty draws a pattern. */
  levels = input<readonly number[]>([])
  count = input(32, { transform: numberAttribute })
  /** From 0 to 1. */
  progress = input(0, { transform: numberAttribute })
  height = input(26, { transform: numberAttribute })
  color = input<string | null>(null)

  protected readonly bars = computed(() => {
    const count = this.count()
    return reduceLevels(this.levels(), count).map((level, at) => ({
      height: 4 + Math.min(1, Math.max(0, level)) * (this.height() - 6),
      played: this.progress() > 0 && (at + 0.5) / count <= this.progress(),
    }))
  })
}
