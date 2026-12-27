import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-media-tile',
  imports: [Icon],
  template: `
    @if (picture(); as url) {
      <img [src]="url" [alt]="label()" />
    } @else if (!video()) {
      <gbt-icon name="image" />
    }
    <ng-content />
    @if (video()) {
      <span class="gbt-media-tile__play"><gbt-icon name="play" /></span>
    }
    @if (caption()) {
      <span class="gbt-media-tile__caption">{{ caption() }}</span>
    }
  `,
  styleUrl: './media-tile.scss',
  host: {
    '[style.width.px]': 'width()',
    '[style.aspect-ratio]': "width() + ' / ' + height()",
    '[style.--from]': 'shades()?.[0]',
    '[style.--to]': 'shades()?.[1]',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MediaTile {
  width = input(280, { transform: numberAttribute })
  height = input(210, { transform: numberAttribute })
  picture = input<string | null>(null)
  label = input('')
  shades = input<readonly [string, string] | null>(null)
  video = input(false, { transform: booleanAttribute })
  caption = input('')
}
