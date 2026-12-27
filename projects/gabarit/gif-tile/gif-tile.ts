import { ChangeDetectionStrategy, Component, input, numberAttribute } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-gif-tile',
  imports: [Icon],
  template: `
    @if (missing()) {
      <span class="gbt-gif-tile__missing">{{ missing() }}</span>
    } @else {
      @if (picture(); as url) {
        <img [src]="url" [attr.alt]="label()" />
      } @else {
        <gbt-icon name="image" />
      }
      <span class="gbt-gif-tile__mark" aria-hidden="true">GIF</span>
    }
  `,
  styleUrl: './gif-tile.scss',
  host: {
    '[style.width.px]': 'width()',
    '[style.height.px]': 'height()',
    '[style.border-radius.px]': 'radius()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GifTile {
  picture = input<string | null>(null)
  label = input('GIF')
  width = input(240, { transform: numberAttribute })
  height = input(160, { transform: numberAttribute })
  radius = input(14, { transform: numberAttribute })
  missing = input('')
}
