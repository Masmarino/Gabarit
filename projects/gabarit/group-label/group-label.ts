import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-group-label',
  template: `<ng-content />`,
  styleUrl: './group-label.scss',
  host: { '[class.gbt-group-label--quiet]': 'quiet()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class GroupLabel {
  quiet = input(false, { transform: booleanAttribute })
}
