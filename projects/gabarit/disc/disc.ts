import { ChangeDetectionStrategy, Component, computed, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-disc',
  imports: [Icon],
  template: `
    @if (icon(); as name) {
      <gbt-icon [name]="name" [style.font-size.px]="iconSize() / 1.25" />
    }
    <ng-content />
  `,
  styleUrl: './disc.scss',
  host: {
    '[style.--size.px]': 'size()',
    '[style.background]': 'ground()',
    '[style.border]': "rim() ? '1px solid ' + rim() : null",
    '[style.box-shadow]': 'light()',
    '[style.color]': 'ink()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Disc {
  size = input(36, { transform: numberAttribute })
  color = input<string | null>(null)
  to = input<string | null>(null)
  rim = input<string | null>(null)
  glow = input(0, { transform: numberAttribute })
  icon = input<string | null>(null)
  iconSize = input(16, { transform: numberAttribute })
  ink = input<string | null>(null)

  protected readonly ground = computed(() =>
    this.color() && this.to()
      ? `linear-gradient(180deg, ${this.color()}, ${this.to()})`
      : this.color(),
  )
  protected readonly light = computed(() =>
    this.glow() > 0 ? `0 0 ${this.glow()}px ${this.color() ?? 'var(--accent)'}` : null,
  )
}
