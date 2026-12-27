import { ChangeDetectionStrategy, Component, computed, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-progress-bar',
  template: `<span class="gbt-progress-bar__done" [style.width.%]="percent()"></span>`,
  styleUrl: './progress-bar.scss',
  host: {
    role: 'progressbar',
    'aria-valuemin': '0',
    'aria-valuemax': '100',
    '[attr.aria-valuenow]': 'percent()',
    '[attr.aria-label]': 'label()',
    '[style.--height.px]': 'height()',
    '[style.--color]': 'color()',
    '[style.--from]': 'from()',
    '[style.--glow.px]': 'glow()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProgressBar {
  /** From 0 to 1. */
  share = input.required<number, unknown>({ transform: numberAttribute })
  label = input.required<string>()
  height = input(6, { transform: numberAttribute })
  color = input<string | null>(null)
  /** Starts a gradient towards `color`. */
  from = input<string | null>(null)
  glow = input(0, { transform: numberAttribute })

  protected readonly percent = computed(() => {
    const share = this.share()
    return Number.isFinite(share) ? Math.round(Math.min(1, Math.max(0, share)) * 100) : 0
  })
}
