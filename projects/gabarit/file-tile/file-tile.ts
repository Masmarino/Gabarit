import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'
import { IconTile } from '@masmarino/gabarit/icon-tile'

@Component({
  selector: 'gbt-file-tile',
  imports: [IconTile],
  template: `
    <gbt-icon-tile [icon]="icon()" [radius]="8" />
    <span class="gbt-file__words">
      <span class="gbt-file__name">{{ name() }}</span>
      <span class="gbt-file__detail">{{ detail() }}</span>
    </span>
    <ng-content />
  `,
  styleUrl: './file-tile.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FileTile {
  name = input.required<string>()
  detail = input('')
  icon = input('file')
}

@Component({
  selector: 'button[gbtFileCard], a[gbtFileCard]',
  imports: [IconTile],
  template: `
    <gbt-icon-tile [icon]="icon()" [radius]="8" />
    <span class="gbt-file__words">
      <span class="gbt-file__name">{{ name() }}</span>
      <span class="gbt-file__detail">{{ detail() }}</span>
    </span>
    <ng-content />
  `,
  styleUrl: './file-card.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FileCard {
  name = input.required<string>()
  detail = input('')
  icon = input('file')
}

@Component({
  selector: 'gbt-file-chip',
  imports: [Icon],
  template: `
    <gbt-icon [name]="icon()" />
    <span class="gbt-file__name">{{ name() }}</span>
    <span class="gbt-file__detail">{{ detail() }}</span>
    <ng-content />
  `,
  styleUrl: './file-chip.scss',
  host: { '[class.gbt-file-chip--dropped]': 'dropped()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FileChip {
  name = input.required<string>()
  detail = input('')
  icon = input('file')
  dropped = input(false, { transform: booleanAttribute })
}
