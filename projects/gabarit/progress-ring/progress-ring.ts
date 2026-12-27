import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  numberAttribute,
} from '@angular/core'

@Component({
  selector: 'gbt-progress-ring',
  template: `
    <svg [attr.viewBox]="'0 0 ' + size() + ' ' + size()" aria-hidden="true">
      <circle
        class="gbt-progress-ring__track"
        [attr.cx]="size() / 2"
        [attr.cy]="size() / 2"
        [attr.r]="radius()"
      />
      @if (percent() > 0) {
        <circle
          class="gbt-progress-ring__done"
          pathLength="100"
          [attr.cx]="size() / 2"
          [attr.cy]="size() / 2"
          [attr.r]="radius()"
          [attr.stroke-dasharray]="percent() + ' 100'"
        />
      }
    </svg>
    <span class="gbt-progress-ring__middle"><ng-content /></span>
  `,
  styleUrl: './progress-ring.scss',
  host: {
    role: 'progressbar',
    'aria-valuemin': '0',
    'aria-valuemax': '100',
    '[attr.aria-valuenow]': 'percent()',
    '[attr.aria-label]': 'label()',
    '[class.gbt-progress-ring--square]': 'square()',
    '[style.--size.px]': 'size()',
    '[style.--thickness]': 'thickness()',
    '[style.--color]': 'color()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ProgressRing {
  /** From 0 to 1. */
  share = input.required<number, unknown>({ transform: numberAttribute })
  label = input.required<string>()
  size = input(40, { transform: numberAttribute })
  thickness = input(4, { transform: numberAttribute })
  color = input<string | null>(null)
  square = input(false, { transform: booleanAttribute })

  protected readonly radius = computed(() => (this.size() - this.thickness()) / 2)
  protected readonly percent = computed(() => {
    const share = this.share()
    return Number.isFinite(share) ? Math.round(Math.min(1, Math.max(0, share)) * 100) : 0
  })
}
