import { booleanAttribute, ChangeDetectionStrategy, Component, input } from '@angular/core'

@Component({
  selector: 'gbt-message-row',
  template: `
    <span class="gbt-message-row__avatar"><ng-content select="[avatar]" /></span>
    <span class="gbt-message-row__words">
      <span class="gbt-message-row__head" [class.gbt-message-row__head--hidden]="grouped()">
        <span class="gbt-message-row__author">{{ author() }}</span>
        <span class="gbt-message-row__time">{{ time() }}</span>
      </span>
      <span class="gbt-message-row__body"><ng-content /></span>
    </span>
  `,
  styleUrl: './message-row.scss',
  host: { '[class.gbt-message-row--grouped]': 'grouped()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MessageRow {
  author = input.required<string>()
  time = input('')
  /** Follows a message of the same person: no name nor avatar, still told to a screen reader. */
  grouped = input(false, { transform: booleanAttribute })
}
