import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  model,
  numberAttribute,
} from '@angular/core'

@Component({
  selector: 'gbt-check-circle',
  template: `
    <button
      type="button"
      class="gbt-check-circle"
      role="checkbox"
      [attr.aria-checked]="checked()"
      [attr.aria-label]="label()"
      [disabled]="disabled()"
      (click)="checked.set(!checked())"
    >
      @if (checked()) {
        <svg viewBox="0 0 24 24" aria-hidden="true" class="gbt-check-circle__done">
          <circle cx="12" cy="12" r="10" />
          <path d="m7.5 12.5 3 3 6-6.5" />
        </svg>
      } @else {
        <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9" /></svg>
      }
    </button>
  `,
  styleUrl: './check-circle.scss',
  host: { '[style.--size.px]': 'size()', '[style.--tint]': 'tint()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CheckCircle {
  label = input.required<string>()
  checked = model(false)
  size = input(20, { transform: numberAttribute })
  tint = input<string | null>(null)
  disabled = input(false, { transform: booleanAttribute })
}
