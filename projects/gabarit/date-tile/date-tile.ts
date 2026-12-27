import { ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-date-tile',
  template: `
    <span class="gbt-date-tile__day">{{ day() }}</span>
    <span class="gbt-date-tile__number">{{ number() }}</span>
  `,
  styleUrl: './date-tile.scss',
  host: { '[style.--tint]': 'tint()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DateTile {
  day = input.required<string>()
  number = input.required<string | number>()
  tint = input<string | null>(null)
}
