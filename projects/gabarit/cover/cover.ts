import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'

@Component({
  selector: 'gbt-cover',
  template: `
    @if (picture(); as url) {
      <img [src]="url" alt="" />
    }
    <ng-content />
  `,
  styleUrl: './cover.scss',
  host: {
    '[style.height.px]': 'height()',
    '[style.--color]': 'color()',
    '[style.--radius.px]': 'radius()',
    '[class.gbt-cover--raised]': 'raised()',
    '[class.gbt-cover--top]': 'top()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Cover {
  picture = input<string | null>(null)
  color = input<string | null>(null)
  height = input(90, { transform: numberAttribute })
  radius = input(12, { transform: numberAttribute })
  /** Darkens its foot for what overlaps it, and casts a shadow. */
  raised = input(false, { transform: booleanAttribute })
  /** Rounds its two top corners only. */
  top = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-plinth',
  template: `<ng-content />`,
  styleUrl: './plinth.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Plinth {}
