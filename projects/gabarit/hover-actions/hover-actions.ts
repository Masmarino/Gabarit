import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-hover-actions',
  template: `<ng-content />`,
  styleUrl: './hover-actions.scss',
  host: { '[class.gbt-hover-actions--raised]': 'raised()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class HoverActions {
  raised = input(false, { transform: booleanAttribute })
}
