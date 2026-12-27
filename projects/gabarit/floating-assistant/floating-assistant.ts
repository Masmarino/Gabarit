import {
  booleanAttribute,
  ChangeDetectionStrategy,
  Component,
  input,
  numberAttribute,
} from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'button[gbtFloatingBubble]',
  template: `<ng-content />`,
  styleUrl: './floating-bubble.scss',
  host: {
    '[style.width.px]': 'size()',
    '[style.height.px]': 'size()',
    '[class.gbt-floating-bubble--docked]': 'docked()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FloatingBubble {
  size = input(56, { transform: numberAttribute })
  docked = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-drop-disc',
  imports: [Icon],
  template: `<gbt-icon [name]="icon()" />`,
  styleUrl: './drop-disc.scss',
  host: { 'aria-hidden': 'true', '[class.gbt-drop-disc--near]': 'near()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DropDisc {
  icon = input('x')
  near = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-pointed-panel',
  template: `
    <span class="gbt-pointed-panel__point"></span>
    <ng-content />
  `,
  styleUrl: './pointed-panel.scss',
  host: {
    role: 'group',
    '[attr.aria-label]': 'label()',
    '[attr.data-side]': 'side()',
    '[style.--at]': "at() === null ? null : at() + 'px'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PointedPanel {
  side = input<'top' | 'right' | 'bottom' | 'left'>('left')
  /** From the side's start, in pixels; centred when `null`. */
  at = input<number | null>(null)
  label = input.required<string>()
}
