import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'

@Component({
  selector: 'gbt-logo-tile',
  template: `
    @if (picture(); as url) {
      <img [src]="url" alt="" />
    } @else {
      {{ initials() }}
    }
  `,
  styleUrl: './logo-tile.scss',
  host: {
    'aria-hidden': 'true',
    '[style.--size.px]': 'size()',
    '[style.--radius.px]': 'radius()',
    '[style.background]': 'color()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LogoTile {
  initials = input.required<string>()
  color = input('var(--primary)')
  picture = input<string | null>(null)
  size = input(30, { transform: numberAttribute })
  radius = input(10, { transform: numberAttribute })
}
