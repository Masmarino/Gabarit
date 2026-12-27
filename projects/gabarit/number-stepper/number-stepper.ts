import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  model,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-number-stepper',
  imports: [Icon],
  template: `
    <span class="gbt-number-stepper__title" aria-hidden="true">{{ label() }}</span>
    <span class="gbt-number-stepper__field">
      <button
        type="button"
        tabindex="-1"
        aria-hidden="true"
        [disabled]="disabled() || value() <= min()"
        (click)="step(-1)"
      >
        <gbt-icon name="minus" />
      </button>
      <span
        class="gbt-number-stepper__value"
        role="spinbutton"
        [attr.tabindex]="disabled() ? -1 : 0"
        [attr.aria-label]="label()"
        [attr.aria-valuenow]="value()"
        [attr.aria-valuemin]="min()"
        [attr.aria-valuemax]="max()"
        [attr.aria-disabled]="disabled() || null"
        (keydown)="keydown($event)"
        >{{ value() }}</span
      >
      <button
        type="button"
        tabindex="-1"
        aria-hidden="true"
        [disabled]="disabled() || value() >= max()"
        (click)="step(1)"
      >
        <gbt-icon name="plus" />
      </button>
    </span>
  `,
  styleUrl: './number-stepper.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class NumberStepper {
  label = input.required<string>()
  value = model(0)
  min = input(0, { transform: numberAttribute })
  max = input(100, { transform: numberAttribute })
  disabled = input(false, { transform: booleanAttribute })

  protected step(by: number): void {
    this.set(this.value() + by)
  }

  protected keydown(event: KeyboardEvent): void {
    if (this.disabled()) return
    const target: Record<string, number> = {
      ArrowUp: this.value() + 1,
      ArrowRight: this.value() + 1,
      ArrowDown: this.value() - 1,
      ArrowLeft: this.value() - 1,
      Home: this.min(),
      End: this.max(),
    }
    if (!(event.key in target)) return
    event.preventDefault()
    this.set(target[event.key])
  }

  private set(value: number): void {
    this.value.set(Math.min(this.max(), Math.max(this.min(), value)))
  }
}
