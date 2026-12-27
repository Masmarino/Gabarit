import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'

@Component({
  selector: 'gbt-long-list',
  template: `<div class="gbt-long-list__rows"><ng-content /></div>`,
  styleUrl: './long-list.scss',
  host: {
    role: 'region',
    tabindex: '0',
    '[attr.aria-label]': 'label()',
    '[class.gbt-long-list--end]': 'fromEnd()',
    '[style.--row.px]': 'rowHeight()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LongList {
  label = input.required<string>()
  fromEnd = input(false, { transform: booleanAttribute })
  /** Estimated height of the rows not drawn yet. */
  rowHeight = input(56, { transform: numberAttribute })
}
