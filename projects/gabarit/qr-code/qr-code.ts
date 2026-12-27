import { ChangeDetectionStrategy, Component, computed, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-qr-code',
  template: `
    <svg
      role="img"
      [attr.aria-label]="label()"
      [attr.viewBox]="'0 0 ' + side() + ' ' + side()"
      shape-rendering="crispEdges"
    >
      <path [attr.d]="path()" />
    </svg>
  `,
  styleUrl: './qr-code.scss',
  host: {
    '[style.width.px]': 'size()',
    '[style.height.px]': 'size()',
    '[style.border-radius.px]': 'radius()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class QrCode {
  /** Row by row, `true` for a dark module. */
  modules = input.required<readonly boolean[]>()
  width = input.required<number>()
  label = input.required<string>()
  size = input(200, { transform: numberAttribute })
  radius = input(0, { transform: numberAttribute })

  protected readonly side = computed(() => this.width() + 8)
  protected readonly path = computed(() => {
    const width = this.width()
    return this.modules()
      .map((dark, at) => (dark ? `M${(at % width) + 4} ${Math.floor(at / width) + 4}h1v1h-1z` : ''))
      .join('')
  })
}
