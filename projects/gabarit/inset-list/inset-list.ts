import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-inset-list',
  template: `<ng-content />`,
  styleUrl: './inset-list.scss',
  host: { role: 'group', '[attr.aria-label]': 'label()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InsetList {
  label = input.required<string>()
}

@Component({
  selector: 'button[gbtInsetRow], a[gbtInsetRow]',
  template: `<ng-content />`,
  styleUrl: './inset-row.scss',
  host: {
    '[attr.aria-current]': "current() ? 'true' : null",
    '[class.gbt-inset-row--current]': 'current()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class InsetRow {
  current = input(false, { transform: booleanAttribute })
}
