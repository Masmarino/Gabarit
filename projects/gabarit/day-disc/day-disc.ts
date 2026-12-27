import { booleanAttribute, ChangeDetectionStrategy, Component, input, output } from '@angular/core'

@Component({
  selector: 'gbt-day-disc',
  template: `
    <button
      type="button"
      class="gbt-day-disc"
      [class.gbt-day-disc--chosen]="chosen()"
      [class.gbt-day-disc--today]="today()"
      [class.gbt-day-disc--outside]="outside()"
      [attr.aria-label]="label()"
      [attr.aria-pressed]="chosen()"
      [attr.aria-current]="today() ? 'date' : null"
      (click)="choose.emit()"
    >
      {{ number() }}
    </button>
  `,
  styleUrl: './day-disc.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DayDisc {
  label = input.required<string>()
  number = input.required<number>()
  chosen = input(false, { transform: booleanAttribute })
  today = input(false, { transform: booleanAttribute })
  outside = input(false, { transform: booleanAttribute })
  choose = output<void>()
}
