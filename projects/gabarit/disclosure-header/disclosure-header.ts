import { booleanAttribute, ChangeDetectionStrategy, Component, input, model } from '@angular/core'
import { Icon } from '@masmarino/gabarit/icon'

@Component({
  selector: 'gbt-disclosure-header',
  imports: [Icon],
  template: `
    <button type="button" [attr.aria-expanded]="open()" (click)="open.set(!open())">
      <gbt-icon
        [name]="
          open()
            ? after()
              ? 'chevron-up'
              : 'chevron-down'
            : after()
              ? 'chevron-down'
              : 'chevron-right'
        "
      />
      <span>{{ title() }}</span>
    </button>
    <ng-content />
  `,
  styleUrl: './disclosure-header.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class DisclosureHeader {
  title = input.required<string>()
  open = model(true)
  /** For a header under its list: the chevron points where the rest unfolds. */
  after = input(false, { transform: booleanAttribute })
}

@Component({
  selector: 'gbt-sidebar-label',
  template: `<ng-content />`,
  styleUrl: './sidebar-label.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SidebarLabel {}
