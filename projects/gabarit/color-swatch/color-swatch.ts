import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
  output,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-color-swatch',
  imports: [Icon],
  template: `
    <button
      type="button"
      class="gbt-color-swatch"
      [class.gbt-color-swatch--chosen]="selected()"
      [class.gbt-color-swatch--tight]="tight()"
      [attr.aria-pressed]="selected()"
      [attr.aria-label]="label()"
      (click)="choose.emit()"
    >
      <span class="gbt-color-swatch__round" [class.gbt-color-swatch__round--none]="!color()">
        @if (!color()) {
          <gbt-icon name="ban" />
        } @else if (check() && selected()) {
          <gbt-icon name="check" />
        }
      </span>
    </button>
  `,
  styleUrl: './color-swatch.scss',
  host: { '[style.--size.px]': 'size()', '[style.--color]': 'color()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ColorSwatch {
  label = input.required<string>()
  color = input<string | null>(null)
  size = input(16, { transform: numberAttribute })
  selected = input(false, { transform: booleanAttribute })
  tight = input(false, { transform: booleanAttribute })
  check = input(false, { transform: booleanAttribute })
  choose = output<void>()
}
