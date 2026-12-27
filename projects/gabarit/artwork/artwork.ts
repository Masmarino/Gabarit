import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  computed,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-artwork',
  imports: [Icon],
  template: `
    @if (picture(); as url) {
      <img [src]="url" [attr.alt]="label()" />
    } @else if (tint()) {
      <svg viewBox="0 0 100 100" aria-hidden="true">
        <circle cx="79" cy="23" r="25" fill="hsl(43 80% 62% / 75%)" />
        <circle
          cx="29"
          cy="86"
          r="45"
          fill="none"
          stroke="rgb(255 255 255 / 45%)"
          stroke-width="1.5"
        />
      </svg>
    } @else {
      <gbt-icon [name]="icon()" [style.font-size.px]="size() * 0.28" />
    }
    <ng-content />
  `,
  styleUrl: './artwork.scss',
  host: {
    '[style.--size.px]': 'size()',
    '[style.--tint]': 'tint()',
    '[style.border-radius.px]': 'corners()',
    '[class.gbt-artwork--tinted]': '!!tint()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Artwork {
  size = input(140, { transform: numberAttribute })
  picture = input<string | null>(null)
  label = input('')
  tint = input<string | null>(null)
  icon = input('music')
  round = input(false, { transform: booleanAttribute })
  radius = input<number | null>(null)

  protected readonly corners = computed(() =>
    this.round() ? this.size() / 2 : (this.radius() ?? Math.max(4, this.size() * 0.1)),
  )
}
